// BoltJointCheck - crates/bjc-app/src/queue/runner.rs
// Works through the jobs of the queue in a thread of its own.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Instant;

use super::awake::Awake;
use super::job::Job;
use super::kept::{self, Ending, Record};
use super::outcome;
use super::process::{self, End};
use crate::i18n::{fill, tr};

/// One project to calculate.
#[derive(Debug, Clone)]
pub struct Task {
    pub job: Job,
    /// Digest of the input, for the record of a run without an answer.
    pub input: String,
}

/// What the thread reports; the projects are named by their files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The computer may fall asleep: the system refuses the lock.
    NotAwake,
    Started(PathBuf),
    Ended(PathBuf),
    /// The result file cannot be written.
    Unwritten(String),
}

/// The thread at work. It ends its running process when it is dropped.
pub struct Runner {
    pub events: Receiver<Event>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

fn record(task: &Task, ending: Ending, detail: String, start: Instant) -> Record {
    Record {
        program: kept::program(),
        input: task.input.clone(),
        ending,
        detail,
        seconds: start.elapsed().as_secs_f64(),
        reports: Vec::new(),
        results: String::new(),
        tightest: None,
        margins: Vec::new(),
    }
}

/// The record that stands in for the answer of the process; none when it
/// wrote its own or was stopped.
fn without_answer(task: &Task, end: End, start: Instant) -> Option<Record> {
    match end {
        End::Finished | End::Stopped => None,
        End::TimeOver => {
            let detail = outcome::time_over(task.job.limit);
            Some(record(task, Ending::TimeOver, detail, start))
        }
        End::Broken(why) => {
            let detail = fill("queue.broken", &[&why]);
            Some(record(task, Ending::Broken, detail, start))
        }
    }
}

fn work(program: &Path, tasks: &[Task], stop: &AtomicBool, sender: &Sender<Event>) {
    for task in tasks {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let project = &task.job.project;
        let _ = sender.send(Event::Started(project.clone()));
        let start = Instant::now();
        let end = process::run(program, &task.job, stop);
        if end == End::Stopped {
            return;
        }
        if let Some(record) = without_answer(task, end, start) {
            if let Err(error) = kept::write(&task.job.kept, &record, None) {
                let path = task.job.kept.display().to_string();
                let _ = sender.send(Event::Unwritten(format!("{path}: {error}")));
            }
        }
        let _ = sender.send(Event::Ended(project.clone()));
    }
}

impl Runner {
    /// Runs the tasks one after the other with `program`; `awake` keeps the
    /// computer from falling asleep meanwhile.
    pub fn start(program: PathBuf, tasks: Vec<Task>, awake: bool) -> Runner {
        let (sender, events) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let signal = stop.clone();
        let worker = thread::spawn(move || {
            let lock = awake.then(Awake::hold);
            if matches!(lock, Some(None)) {
                let _ = sender.send(Event::NotAwake);
            }
            work(&program, &tasks, &signal, &sender);
        });
        Runner {
            events,
            stop,
            worker: Some(worker),
        }
    }

    pub fn ended(&self) -> bool {
        self.worker.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Ends the running process and waits for it.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The remark that the computer may fall asleep.
pub fn not_awake() -> &'static str {
    tr("queue.not_awake")
}
