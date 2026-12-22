// BoltJointCheck - crates/bjc-app/src/queue/running.rs
// Starts, follows and stops the calculations of the queue.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;
use std::time::Instant;

use super::entry::Entry;
use super::job::{Job, Settings};
use super::runner::{self, Event, Runner, Task};
use super::Queue;
use crate::i18n::fill;

impl Queue {
    fn task(&self, entry: &Entry) -> Task {
        Task {
            job: Job {
                project: entry.listed.path.clone(),
                kept: entry.kept(&self.folder()),
                reports: self.plan.reports(),
                limit: self.plan.seconds(),
                settings: self.settings.clone(),
            },
            input: entry.look.input.clone(),
        }
    }

    /// Starts `program` for every open project.
    pub fn start(&mut self, program: &Path, settings: Settings) {
        if self.is_running() {
            return;
        }
        self.message = None;
        self.settings = settings;
        self.taken.clear();
        self.refresh();
        self.launch(program);
    }

    /// Takes up the open projects that this start has not seen yet.
    fn launch(&mut self, program: &Path) {
        let open = self.open();
        let entries = open.iter().map(|&index| &self.entries[index]);
        let fresh = entries.filter(|entry| !self.taken.contains(&entry.listed.path));
        let tasks: Vec<Task> = fresh.map(|entry| self.task(entry)).collect();
        if tasks.is_empty() {
            return;
        }
        if let Err(error) = std::fs::create_dir_all(self.folder()) {
            let folder = self.folder().display().to_string();
            self.message = Some(fill("queue.unwritten", &[&folder, &error.to_string()]));
            return;
        }
        let paths = tasks.iter().map(|task| task.job.project.clone());
        self.waiting = paths.collect();
        self.taken.extend(self.waiting.iter().cloned());
        let awake = self.plan.awake;
        self.runner = Some(Runner::start(program.to_path_buf(), tasks, awake));
    }

    /// Stops the running calculation; its project stays open.
    pub fn stop(&mut self) {
        if let Some(mut runner) = self.runner.take() {
            runner.stop();
            self.follow(&runner);
        }
        self.waiting.clear();
        self.current = None;
    }

    fn follow(&mut self, runner: &Runner) -> bool {
        let mut changed = false;
        for event in runner.events.try_iter() {
            changed = true;
            match event {
                Event::NotAwake => self.message = Some(runner::not_awake().to_string()),
                Event::Unwritten(why) => self.message = Some(why),
                Event::Started(path) => {
                    self.waiting.remove(&path);
                    self.current = Some((path, Instant::now()));
                }
                Event::Ended(path) => {
                    self.current = None;
                    let folder = self.folder();
                    let own = |entry: &&mut Entry| entry.listed.path == path;
                    if let Some(entry) = self.entries.iter_mut().find(own) {
                        entry.read_record(&folder);
                    }
                }
            }
        }
        changed
    }

    /// Follows the running queue and takes up projects that were added
    /// meanwhile. Returns true when something changed.
    pub fn poll(&mut self, program: &Path) -> bool {
        let Some(runner) = self.runner.take() else {
            return false;
        };
        let ended = runner.ended();
        let changed = self.follow(&runner);
        if !ended {
            self.runner = Some(runner);
            return changed;
        }
        self.waiting.clear();
        self.current = None;
        self.refresh();
        self.launch(program);
        true
    }
}
