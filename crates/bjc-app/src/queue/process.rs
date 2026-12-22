// BoltJointCheck - crates/bjc-app/src/queue/process.rs
// Runs one job of the queue in a process of its own and waits for it.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStderr, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::job::{Job, FLAG};
use crate::speed::system::quiet;

/// Interval at which the end of the process is looked for.
const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// Time beyond its own limit after which the process is ended from outside.
const GRACE: Duration = Duration::from_secs(60);

/// How the process ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    Finished,
    Stopped,
    TimeOver,
    /// It ended without a result file, with its last line.
    Broken(String),
}

/// Reads all lines and keeps the last one, so that the pipe never fills up.
fn last_line(pipe: Option<ChildStderr>) -> JoinHandle<String> {
    thread::spawn(move || {
        let Some(pipe) = pipe else {
            return String::new();
        };
        let lines = BufReader::new(pipe).lines().map_while(Result::ok);
        let filled = lines.filter(|line| !line.trim().is_empty());
        filled.last().unwrap_or_default()
    })
}

fn wait(process: &mut Child, limit: Duration, stop: &AtomicBool) -> End {
    let deadline = Instant::now() + limit + GRACE;
    loop {
        match process.try_wait() {
            Ok(Some(status)) if status.success() => return End::Finished,
            Ok(Some(status)) => return End::Broken(status.to_string()),
            Err(error) => return End::Broken(error.to_string()),
            Ok(None) => {}
        }
        let stopped = stop.load(Ordering::Relaxed);
        if stopped || Instant::now() > deadline {
            let _ = process.kill();
            let _ = process.wait();
            return if stopped { End::Stopped } else { End::TimeOver };
        }
        thread::sleep(POLL_INTERVAL);
    }
}

/// Runs `job` with `program` until it ends, its time is over or `stop` is
/// set.
pub fn run(program: &Path, job: &Job, stop: &AtomicBool) -> End {
    let text = match toml::to_string(job) {
        Ok(text) => text,
        Err(error) => return End::Broken(error.to_string()),
    };
    let mut command = Command::new(program);
    command
        .arg(FLAG)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    quiet(&mut command);
    let mut process = match command.spawn() {
        Ok(process) => process,
        Err(error) => return End::Broken(error.to_string()),
    };
    let last = last_line(process.stderr.take());
    // A process that ends before it has read the job shows in its status.
    if let Some(mut input) = process.stdin.take() {
        let _ = input.write_all(text.as_bytes());
    }
    let end = wait(&mut process, Duration::from_secs(job.limit), stop);
    let last = last.join().unwrap_or_default();
    match end {
        End::Broken(status) if !last.is_empty() => End::Broken(format!("{last} ({status})")),
        end => end,
    }
}
