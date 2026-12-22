// BoltJointCheck - crates/bjc-app/src/queue/mod.rs
// Projects that calculate one after the other.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The user lists projects, starts the queue and reads the results later.
//! Every project runs in a process of its own, those without finite
//! elements first and the longest last. A result file beside the reports
//! keeps how it went, so the queue goes on after a break where it stood.
//! The project files are only read.

pub mod awake;
pub mod command;
pub mod entry;
pub mod job;
pub mod kept;
pub mod outcome;
pub mod overview;
pub mod plan;
pub mod process;
pub mod runner;
mod running;
pub mod words;

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use entry::{Entry, Standing};
use job::Settings;
use kept::Ending;
use plan::Plan;
use runner::Runner;

use crate::series::projects::Member;

/// What the queue does with a project at the moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Calculates since this time.
    Running(Duration),
    Waiting,
    Resting(Standing),
}

#[derive(Default)]
pub struct Queue {
    plan: Plan,
    entries: Vec<Entry>,
    runner: Option<Runner>,
    settings: Settings,
    /// Projects that the running queue has taken up.
    taken: HashSet<PathBuf>,
    waiting: HashSet<PathBuf>,
    current: Option<(PathBuf, Instant)>,
    /// What went wrong beside the calculations.
    pub message: Option<String>,
}

impl Queue {
    pub fn new(plan: Plan) -> Queue {
        Queue {
            plan,
            ..Queue::default()
        }
    }

    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The choices that stay free while the queue calculates; they count
    /// for the projects of the next start.
    pub fn plan_mut(&mut self) -> &mut Plan {
        &mut self.plan
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn folder(&self) -> PathBuf {
        self.plan.folder.clone().unwrap_or_default()
    }

    /// Reads the listed projects that are not read yet and looks again at
    /// those that have changed.
    pub fn refresh(&mut self) {
        let folder = self.folder();
        for entry in &mut self.entries {
            entry.refresh();
        }
        for listed in &self.plan.projects[self.entries.len()..] {
            self.entries.push(Entry::new(listed.clone(), &folder));
        }
    }

    /// Adds projects and returns how many are new in the list.
    pub fn add(&mut self, paths: &[PathBuf]) -> usize {
        let new = paths.iter().filter(|path| self.plan.add(path).is_some());
        let count = new.count();
        self.refresh();
        count
    }

    /// Adds the variants of a series.
    pub fn add_series(&mut self, variants: Vec<(PathBuf, Member)>) {
        for (path, member) in variants {
            self.plan.add_member(&path, member);
        }
        self.refresh();
    }

    pub fn remove(&mut self, index: usize) {
        if !self.is_running() && index < self.entries.len() {
            self.entries.remove(index);
            self.plan.remove(index);
        }
    }

    /// Takes another folder for the results.
    pub fn set_folder(&mut self, folder: PathBuf) {
        for entry in &mut self.entries {
            entry.read_record(&folder);
        }
        self.plan.folder = Some(folder);
    }

    pub fn is_running(&self) -> bool {
        self.runner.is_some()
    }

    pub fn status(&self, entry: &Entry) -> Status {
        let path = &entry.listed.path;
        match &self.current {
            Some((current, since)) if current == path => Status::Running(since.elapsed()),
            _ if self.waiting.contains(path) => Status::Waiting,
            _ => Status::Resting(entry.standing()),
        }
    }

    /// Places of the projects that have something to calculate, the
    /// quickest first.
    pub fn open(&self) -> Vec<usize> {
        let (folder, reports) = (self.folder(), self.plan.reports());
        let open = |index: &usize| self.entries[*index].is_open(&folder, &reports);
        let mut found: Vec<usize> = (0..self.entries.len()).filter(open).collect();
        found.sort_by_key(|&index| self.entries[index].look.effort);
        found
    }

    /// How many projects of this start are done, and how many it has; none
    /// while the queue rests.
    pub fn progress(&self) -> Option<(usize, usize)> {
        let open = self.waiting.len() + usize::from(self.current.is_some());
        let total = self.taken.len();
        self.is_running().then(|| (total - open.min(total), total))
    }

    /// Order for reading the results: what needs attention comes first.
    /// While the queue calculates every project keeps its place.
    pub fn order(&self) -> Vec<usize> {
        let mut found: Vec<usize> = (0..self.entries.len()).collect();
        if !self.is_running() {
            found.sort_by_key(|&index| rank(self.entries[index].standing()));
        }
        found
    }
}

fn rank(standing: Standing) -> u8 {
    match standing {
        Standing::Done(Ending::Failed) => 0,
        Standing::Done(Ending::NoResult | Ending::TimeOver | Ending::Broken | Ending::Input) => 1,
        Standing::Fault => 2,
        Standing::Done(Ending::Judgement) => 3,
        Standing::Open | Standing::Stale => 4,
        Standing::Done(Ending::Fulfilled) => 5,
    }
}
