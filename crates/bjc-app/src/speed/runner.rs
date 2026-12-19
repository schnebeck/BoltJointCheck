// BoltJointCheck - crates/bjc-app/src/speed/runner.rs
// Runs of the speed test beside the window and the report at their end.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use bjc_fem::accel;

use super::report::{Ending, Measured};
use super::{child, schedule, system, Setup, LARGE_GRADE};

/// Longest time of the whole test; no run starts that would end later.
pub const TEST_SECONDS: f64 = 55.0 * 60.0;

/// Longest time of one run.
const RUN_SECONDS: f64 = 20.0 * 60.0;

/// Main memory below which the large model is left out, in GiB.
const LARGE_MEMORY_GIB: f64 = 12.0;

/// Run time of the large model against the program's mesh, as expected
/// before the first large run: about three times on the machines measured.
const LARGE_FACTOR: f64 = 4.0;

/// Most lines kept of the output of one run.
const LINES: usize = 4000;

/// What the test reports to the window.
pub enum Event {
    /// Run `index` of `count` starts.
    Started {
        index: usize,
        count: usize,
        setup: Setup,
    },
    /// The test ended with the report file or the reason it is missing,
    /// and the fastest setting with forces equal to the reference.
    Done {
        report: Result<PathBuf, String>,
        best: Option<Setup>,
    },
}

/// Starts the test in a thread; it ends early once `stop` is set.
pub fn start(stop: Arc<AtomicBool>) -> std::sync::mpsc::Receiver<Event> {
    let (sender, receiver) = channel();
    thread::spawn(move || test(&stop, &sender));
    receiver
}

fn test(stop: &AtomicBool, sender: &Sender<Event>) {
    let begun = Instant::now();
    let card = accel::found().is_some();
    let mut machine = system::describe();
    let search = accel::search_record();
    let mut runs = schedule(num_cpus::get_physical(), card);
    if let Some(gib) = system::memory_gib(&machine).filter(|&gib| gib < LARGE_MEMORY_GIB) {
        machine.push(format!("large model left out: {gib:.1} GiB of memory"));
        runs.retain(|setup| !setup.large);
    }
    let mut measured = Vec::new();
    let mut longest = [0.0f64; 2];
    for (index, setup) in runs.iter().enumerate() {
        let elapsed = begun.elapsed().as_secs_f64();
        let expected = if setup.large {
            longest[1].max(LARGE_FACTOR * longest[0])
        } else {
            longest[0]
        };
        if stop.load(Ordering::Relaxed) || elapsed + expected > TEST_SECONDS {
            break;
        }
        let count = runs.len();
        let _ = sender.send(Event::Started {
            index,
            count,
            setup: *setup,
        });
        let run = one(*setup, stop);
        let slot = &mut longest[usize::from(setup.large)];
        *slot = slot.max(run.seconds);
        measured.push(run);
    }
    let complete = measured.len() == runs.len();
    let (text, best) = super::text::compose(&machine, &search, &measured, complete);
    let report = write(&text);
    let _ = sender.send(Event::Done { report, best });
}

/// One run in a process of its own.
fn one(setup: Setup, stop: &AtomicBool) -> Measured {
    let start = Instant::now();
    let ending = |ending, output: Vec<String>, trace: Vec<String>| Measured {
        setup,
        output,
        trace,
        seconds: start.elapsed().as_secs_f64(),
        ending,
    };
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(error) => return ending(Ending::NotStarted(error.to_string()), vec![], vec![]),
    };
    let flag = |on: bool| if on { "1" } else { "0" };
    let mut command = Command::new(program);
    command
        .args([child::FLAG, flag(setup.card), flag(setup.single)])
        .env("BJC_FEM_THREADS", setup.threads.to_string())
        .env("FEM_CONTACT_TRACE", "1")
        .env(
            "BJC_FEM_TET_GRADE",
            if setup.large { LARGE_GRADE } else { "" },
        )
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    system::quiet(&mut command);
    let mut process = match command.spawn() {
        Ok(process) => process,
        Err(error) => return ending(Ending::NotStarted(error.to_string()), vec![], vec![]),
    };
    let output = collect(process.stdout.take());
    let trace = collect(process.stderr.take());
    let end = wait(&mut process, stop);
    let lines = |reader: JoinHandle<Vec<String>>| reader.join().unwrap_or_default();
    ending(end, lines(output), lines(trace))
}

fn wait(process: &mut Child, stop: &AtomicBool) -> Ending {
    let deadline = Instant::now() + Duration::from_secs_f64(RUN_SECONDS);
    loop {
        match process.try_wait() {
            Ok(Some(status)) => return Ending::Exited(status.code().unwrap_or(-1)),
            Err(error) => return Ending::NotStarted(error.to_string()),
            Ok(None) => {}
        }
        let cancelled = stop.load(Ordering::Relaxed);
        if cancelled || Instant::now() > deadline {
            let _ = process.kill();
            let _ = process.wait();
            return if cancelled {
                Ending::Cancelled
            } else {
                Ending::TimedOut
            };
        }
        thread::sleep(Duration::from_millis(200));
    }
}

/// Reads a pipe in a thread of its own, so that neither pipe fills up.
fn collect<R: Read + Send + 'static>(pipe: Option<R>) -> JoinHandle<Vec<String>> {
    thread::spawn(move || {
        let Some(pipe) = pipe else {
            return Vec::new();
        };
        let mut kept = Vec::new();
        for line in BufReader::new(pipe).lines() {
            let Ok(line) = line else {
                break;
            };
            if kept.len() < LINES {
                kept.push(line);
            }
        }
        kept
    })
}

/// Writes the report into the folder of the program in the documents,
/// without a documents folder into `BoltJointCheck` in the home folder, else into
/// the folder for temporary files.
fn write(text: &str) -> Result<PathBuf, String> {
    let home = || dirs::home_dir().map(|home| home.join("BoltJointCheck"));
    let folders = [
        crate::examples::program_folder(),
        home(),
        Some(std::env::temp_dir()),
    ];
    let stamp = chrono::Local::now().format("%Y-%m-%d-%H%M");
    let name = format!("{}-{stamp}.txt", crate::i18n::tr("speed.file"));
    let mut failure = String::from("no folder");
    for folder in folders.into_iter().flatten() {
        let path = folder.join(&name);
        let written = std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(&path, text));
        match written {
            Ok(()) => return Ok(path),
            Err(error) => failure = format!("{}: {error}", folder.display()),
        }
    }
    Err(failure)
}
