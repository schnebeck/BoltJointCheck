// BoltJointCheck - crates/bjc-app/src/fem_run.rs
// Finite element calculation in a worker thread and its state.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The calculation takes seconds to minutes, so it runs beside the window.
//! A result belongs to the joint it was made from: once the input differs,
//! the result is dropped and a worker that still runs gets the stop
//! signal, which ends it at its next round. One worker runs at a time; a
//! request made meanwhile waits for the stopped worker to answer.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;
use std::time::Instant;

use bjc_core::fem::BoltModel;
use bjc_core::model::Joint;
use bjc_fem::{analyse, Analysis, BoltMode, Finding, Options, Progress, Stop};

/// Why a run gave no result.
#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    /// Findings of the input hold the run back.
    Input,
    Finding(Finding),
    /// The worker ended without an answer.
    Worker,
}

pub type Outcome = Result<Box<Analysis>, Failure>;

/// The calculation of one joint; it ends early once the signal is set.
pub type Solver = fn(&Joint, &Stop) -> Result<Analysis, Finding>;

/// What the window shows for the current input.
pub enum State<'a> {
    /// No run was asked for.
    Idle,
    Running {
        seconds: f64,
        /// Where the calculation stands; none while a stopped run ends.
        progress: Option<Progress>,
    },
    Done(&'a Outcome),
}

struct Job {
    joint: Joint,
    receiver: Receiver<Outcome>,
    stop: Stop,
}

struct Wanted {
    joint: Joint,
    since: Instant,
}

pub struct FemRun {
    /// The calculation runs on confirmation.
    pub enabled: bool,
    solver: Solver,
    job: Option<Job>,
    wanted: Option<Wanted>,
    result: Option<(Joint, Outcome)>,
}

fn guideline(joint: &Joint, stop: &Stop) -> Result<Analysis, Finding> {
    let mode = match joint.fem.bolt {
        BoltModel::Guideline => BoltMode::Guideline,
        BoltModel::Cylinder => BoltMode::CylinderEnds,
        BoltModel::Solid => BoltMode::Solid,
    };
    let options = Options {
        mode,
        stop: Some(stop.clone()),
        ..Options::default()
    };
    analyse(joint, &options)
}

impl Default for FemRun {
    fn default() -> FemRun {
        FemRun::with_solver(guideline)
    }
}

fn work(solver: Solver, joint: &Joint, stop: &Stop) -> Outcome {
    let caught = catch_unwind(AssertUnwindSafe(|| solver(joint, stop)));
    match caught {
        Ok(Ok(analysis)) => Ok(Box::new(analysis)),
        Ok(Err(finding)) => Err(Failure::Finding(finding)),
        Err(_) => Err(Failure::Worker),
    }
}

impl FemRun {
    pub fn with_solver(solver: Solver) -> FemRun {
        FemRun {
            enabled: false,
            solver,
            job: None,
            wanted: None,
            result: None,
        }
    }

    /// Asks for the result of `joint`. `blocked` says that findings of the
    /// input hold the run back.
    pub fn request(&mut self, joint: &Joint, blocked: bool) {
        self.wanted = None;
        if blocked {
            self.result = Some((joint.clone(), Err(Failure::Input)));
            self.halt();
            return;
        }
        self.result = None;
        self.wanted = Some(Wanted {
            joint: joint.clone(),
            since: Instant::now(),
        });
        self.halt();
        self.launch();
    }

    /// Stops a worker whose joint is not the wanted one.
    fn halt(&self) {
        let Some(job) = &self.job else {
            return;
        };
        let wanted = self.wanted.as_ref().map(|wanted| &wanted.joint);
        if wanted != Some(&job.joint) {
            job.stop.store(true, Ordering::Relaxed);
        }
    }

    /// Starts the worker for the wanted joint unless one is at work.
    fn launch(&mut self) {
        let Some(wanted) = &self.wanted else {
            return;
        };
        if self.job.is_some() {
            return;
        }
        let (sender, receiver) = channel();
        let solver = self.solver;
        let joint = wanted.joint.clone();
        let task = joint.clone();
        let stop = Stop::default();
        let signal = stop.clone();
        let spawned = thread::Builder::new()
            .name("fem".to_string())
            .spawn(move || {
                // The window may have closed; then nobody waits for the answer.
                let _ = sender.send(work(solver, &task, &signal));
            });
        match spawned {
            Ok(_) => {
                self.job = Some(Job {
                    joint,
                    receiver,
                    stop,
                })
            }
            Err(_) => {
                self.result = Some((joint, Err(Failure::Worker)));
                self.wanted = None;
            }
        }
    }

    /// Takes the answer of the worker if it has arrived. Returns true when
    /// the state changed.
    pub fn poll(&mut self) -> bool {
        let Some(job) = &self.job else {
            return false;
        };
        let outcome = match job.receiver.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err(Failure::Worker),
        };
        let Some(job) = self.job.take() else {
            return false;
        };
        let wanted = self.wanted.as_ref().map(|wanted| &wanted.joint);
        let stopped = job.stop.load(Ordering::Relaxed);
        if wanted == Some(&job.joint) && !stopped {
            self.result = Some((job.joint, outcome));
            self.wanted = None;
        } else {
            self.launch();
        }
        true
    }

    /// Stops the running calculation; its joint stays without a result.
    pub fn cancel(&mut self) {
        self.wanted = None;
        self.halt();
    }

    /// Drops the result and stops the worker.
    pub fn clear(&mut self) {
        self.result = None;
        self.cancel();
    }

    /// Drops what does not belong to `joint`.
    pub fn sync(&mut self, joint: &Joint) {
        let enabled = self.enabled;
        let stale = |held: &Joint| !enabled || held != joint;
        if self.result.as_ref().is_some_and(|(held, _)| stale(held)) {
            self.result = None;
        }
        if self.wanted.as_ref().is_some_and(|held| stale(&held.joint)) {
            self.wanted = None;
        }
        self.halt();
    }

    pub fn state(&self) -> State<'_> {
        if let Some(wanted) = &self.wanted {
            let seconds = wanted.since.elapsed().as_secs_f64();
            let progress = self
                .job
                .as_ref()
                .filter(|job| job.joint == wanted.joint)
                .map(|job| job.stop.progress());
            return State::Running { seconds, progress };
        }
        match &self.result {
            Some((_, outcome)) => State::Done(outcome),
            None => State::Idle,
        }
    }

    /// True while a result is awaited.
    pub fn waits(&self) -> bool {
        self.wanted.is_some()
    }

    /// The finished calculation of the current input.
    pub fn analysis(&self) -> Option<&Analysis> {
        match self.state() {
            State::Done(Ok(analysis)) => Some(analysis),
            _ => None,
        }
    }
}
