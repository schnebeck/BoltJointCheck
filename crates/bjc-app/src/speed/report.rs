// BoltJointCheck - crates/bjc-app/src/speed/report.rs
// Report of the speed test: machine, card search, times and forces.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Setup;
use crate::i18n::{fill, tr};

/// Largest deviation of the bolt results that counts as equal, relative
/// to the largest value of each quantity.
pub const EQUAL: f64 = 1e-6;

/// Largest deviation that a setting may show and still be chosen: a tenth
/// of the tolerance at which the contact rounds count the results as
/// steady. Within it, two runs differ only by the round they stopped in.
pub const ALLOWED: f64 = 1e-3;

/// How a run ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Ending {
    Exited(i32),
    TimedOut,
    Cancelled,
    NotStarted(String),
}

/// One run as the runner saw it.
#[derive(Debug, Clone)]
pub struct Measured {
    pub setup: Setup,
    /// Standard output of the run, one fact per line.
    pub output: Vec<String>,
    /// Standard error of the run, the trace of the solver.
    pub trace: Vec<String>,
    pub seconds: f64,
    pub ending: Ending,
}

impl Measured {
    pub(super) fn fact(&self, key: &str) -> Option<&str> {
        self.output
            .iter()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(' '))
    }

    pub(super) fn number(&self, key: &str) -> Option<f64> {
        self.fact(key)?.parse().ok()
    }

    /// Force, bending moment and residual clamp force of each bolt.
    fn bolts(&self) -> Vec<[f64; 3]> {
        let rows = self
            .output
            .iter()
            .filter_map(|line| line.strip_prefix("bolt "));
        let values = rows.map(|row| {
            let mut numbers = row.split(' ').skip(1).filter_map(|word| word.parse().ok());
            [0; 3].map(|_| numbers.next().unwrap_or(f64::NAN))
        });
        values.collect()
    }

    pub(super) fn succeeded(&self) -> bool {
        self.ending == Ending::Exited(0) && self.number("total").is_some()
    }
}

/// Largest deviation of the bolt results of `run` from `reference`; none
/// when either has no result.
pub fn deviation(reference: &Measured, run: &Measured) -> Option<f64> {
    let (base, other) = (reference.bolts(), run.bolts());
    if !reference.succeeded() || !run.succeeded() || base.is_empty() || base.len() != other.len() {
        return None;
    }
    let mut largest = 0.0f64;
    for column in 0..3 {
        let scale = base.iter().map(|row| row[column].abs()).fold(0.0, f64::max);
        for (a, b) in base.iter().zip(&other) {
            let difference = (a[column] - b[column]).abs() / scale.max(f64::MIN_POSITIVE);
            largest = largest.max(if difference.is_nan() {
                f64::INFINITY
            } else {
                difference
            });
        }
    }
    Some(largest)
}

/// Name of a setting in the words of the user.
pub fn label(setup: Setup) -> String {
    let key = match (setup.card, setup.single) {
        (false, false) => "speed.setup_processor",
        (false, true) => "speed.setup_single",
        (true, false) => "speed.setup_card",
        (true, true) => "speed.setup_card_single",
    };
    let text = fill(
        "speed.setup_threads",
        &[tr(key), &setup.threads.to_string()],
    );
    if setup.large {
        fill("speed.large", &[&text])
    } else {
        text
    }
}

pub(super) fn ending(run: &Measured, reference: Option<&Measured>) -> String {
    match &run.ending {
        Ending::Exited(0) => match reference.and_then(|base| deviation(base, run)) {
            Some(value) if value <= EQUAL => tr("speed.equal").to_string(),
            Some(value) if value <= ALLOWED => {
                fill("speed.deviation_allowed", &[&format!("{value:.1e}")])
            }
            Some(value) => fill("speed.deviation", &[&format!("{value:.1e}")]),
            None => tr("speed.no_result").to_string(),
        },
        Ending::Exited(code) => fill("speed.failed", &[&code.to_string()]),
        Ending::TimedOut => tr("speed.timed_out").to_string(),
        Ending::Cancelled => tr("speed.cancelled").to_string(),
        Ending::NotStarted(why) => fill("speed.not_started", &[why.as_str()]),
    }
}
