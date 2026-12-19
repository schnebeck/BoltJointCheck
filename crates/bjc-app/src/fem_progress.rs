// BoltJointCheck - crates/bjc-app/src/fem_progress.rs
// Words for the progress of a running finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The step of the calculation in words and, in the contact rounds, the
//! pairs that still change and how far the results still move against the
//! change at which they count as steady.

use bjc_fem::{Progress, Step};

use crate::i18n::{fill, tr};
use crate::texts::format_number;

fn step_name(step: Step) -> &'static str {
    match step {
        Step::Mesh => tr("fem.step_mesh"),
        Step::Assemble => tr("fem.step_assemble"),
        Step::Preload => tr("fem.step_preload"),
        Step::Load => tr("fem.step_load"),
        Step::Plates => tr("fem.step_plates"),
        Step::Span => tr("fem.step_span"),
    }
}

/// The step as "step n of m: name".
pub fn step_line(progress: &Progress) -> String {
    let number = progress.step.number().to_string();
    let count = Step::COUNT.to_string();
    fill("fem.step", &[&number, &count, step_name(progress.step)])
}

/// The state of the contact rounds; none outside of them.
pub fn round_line(progress: &Progress) -> Option<String> {
    if progress.round == 0 {
        return None;
    }
    let round = progress.round.to_string();
    let changed = progress.changed.to_string();
    let line = match (progress.change, progress.steady) {
        (Some(change), Some(steady)) => {
            let change = format_number(change, 1);
            let steady = format_number(steady, 1);
            fill("fem.round_change", &[&round, &changed, &change, &steady])
        }
        _ => fill("fem.round", &[&round, &changed]),
    };
    Some(line)
}

/// One line for a log: time, step and round.
pub fn log_line(seconds: f64, progress: &Progress) -> String {
    let seconds = format_number(seconds.floor(), 0);
    let mut line = fill("fem.running", &[&seconds]);
    line.push(' ');
    line.push_str(&step_line(progress));
    if let Some(round) = round_line(progress) {
        line.push_str(", ");
        line.push_str(&round);
    }
    line
}
