// BoltJointCheck - crates/bjc-fem/src/watch.rs
// Stop signal, progress and time limit of a calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The calculation asks the watch between its stages and before every
//! round of the contact iteration. The watch ends the calculation with a
//! named finding when the caller has set the stop signal or the time
//! allowed has passed. Through the same handle the calculation tells the
//! caller where it stands: the step and, in the contact iteration, the
//! round with the pairs that still change and the change of the results.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::finding::Finding;

/// Steps of a calculation in their order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Mesh,
    Assemble,
    Preload,
    Load,
    /// The preload of the free plates (see `free_parts`).
    Plates,
    Span,
}

impl Step {
    pub const COUNT: usize = 6;

    /// Number of the step, counted from 1.
    pub fn number(self) -> usize {
        match self {
            Step::Mesh => 1,
            Step::Assemble => 2,
            Step::Preload => 3,
            Step::Load => 4,
            Step::Plates => 5,
            Step::Span => 6,
        }
    }
}

/// Where a running calculation stands.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Progress {
    pub step: Step,
    /// Round of the contact iteration in the step; 0 outside of it.
    pub round: usize,
    /// Contact pairs that change their state in the last round.
    pub changed: usize,
    /// Largest change of the watched results in the last round, in
    /// percent; none before the second round.
    pub change: Option<f64>,
    /// Change below which the results count as steady, in percent.
    pub steady: Option<f64>,
}

/// Handle shared between the caller and a running calculation: the caller
/// sets the stop signal and reads the progress.
#[derive(Debug, Clone, Default)]
pub struct Stop {
    signal: Arc<AtomicBool>,
    progress: Arc<Mutex<Progress>>,
}

impl Stop {
    pub fn store(&self, stopped: bool, order: Ordering) {
        self.signal.store(stopped, order);
    }

    pub fn load(&self, order: Ordering) -> bool {
        self.signal.load(order)
    }

    /// The progress as the calculation last reported it.
    pub fn progress(&self) -> Progress {
        match self.progress.lock() {
            Ok(progress) => progress.clone(),
            Err(_) => Progress::default(),
        }
    }

    fn report(&self, update: impl FnOnce(&mut Progress)) {
        if let Ok(mut progress) = self.progress.lock() {
            update(&mut progress);
        }
    }
}

#[derive(Debug, Clone)]
pub struct Watch {
    stop: Option<Stop>,
    started: Instant,
    seconds: f64,
}

impl Watch {
    /// A watch that starts now and allows the given time.
    pub fn new(stop: Option<Stop>, seconds: f64) -> Watch {
        Watch {
            stop,
            started: Instant::now(),
            seconds,
        }
    }

    pub fn seconds(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    /// Reports the start of `step`.
    pub fn step(&self, step: Step) {
        if let Some(stop) = &self.stop {
            stop.report(|progress| {
                *progress = Progress {
                    step,
                    ..Progress::default()
                }
            });
        }
    }

    /// Reports a finished round of the contact iteration.
    pub fn round(&self, round: usize, changed: usize, change: Option<f64>, steady: Option<f64>) {
        if let Some(stop) = &self.stop {
            stop.report(|progress| {
                progress.round = round;
                progress.changed = changed;
                progress.change = change;
                progress.steady = steady;
            });
        }
    }

    pub fn check(&self) -> Result<(), Finding> {
        let stopped = |stop: &Stop| stop.load(Ordering::Relaxed);
        if self.stop.as_ref().is_some_and(stopped) {
            return Err(Finding::Stopped);
        }
        if self.seconds() > self.seconds {
            return Err(Finding::Duration {
                seconds: self.seconds,
            });
        }
        Ok(())
    }
}
