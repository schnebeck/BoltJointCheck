// MCalc - crates/mcalc-app/src/verdict.rs
// The overall verdict of the verification, for the window and the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every verification row of the result tables ends in the label
//! `verdict.fulfilled` or `verdict.failed`. The verdict counts them over all calculations, the one with
//! the loads of the finite element method included. It is passed when
//! every row holds, failed with the failing rows named when one does not,
//! and failed as well when a calculation broke off. Rows without a verdict,
//! such as those without a load, do not count.

use mcalc_core::table::{Cell, ResultTable};

use crate::fem_run::State;
use crate::fem_verify;
use crate::i18n::{fill, tr};
use crate::session::{Checked, Session};
use crate::texts::{cell_text, table_title};

pub const FULFILLED: &str = "verdict.fulfilled";
pub const FAILED: &str = "verdict.failed";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Passed,
    Failed,
    /// The verification with the loads of the finite element method is
    /// still to come.
    Pending,
}

/// The verdict as it is shown: its outcome, a headline and the lines below.
#[derive(Clone, Debug)]
pub struct Verdict {
    pub outcome: Outcome,
    pub headline: String,
    pub lines: Vec<String>,
}

/// The texts that name a row: its cells up to the first number, such as
/// the step and the quantity or the face of a bearing.
fn naming(row: &[Cell]) -> String {
    let leading = row
        .iter()
        .take_while(|cell| !matches!(cell, Cell::Number(_)));
    let texts: Vec<String> = leading.map(|cell| cell_text(cell, 0)).collect();
    texts.join(" ")
}

#[derive(Default)]
struct Tally {
    fulfilled: usize,
    /// Step, quantity and table of each failing row.
    failed: Vec<String>,
    broken: bool,
    pending: bool,
}

impl Tally {
    fn count(&mut self, tables: &[ResultTable]) {
        for table in tables {
            for row in &table.rows {
                if row.contains(&Cell::Label(FULFILLED)) {
                    self.fulfilled += 1;
                }
                if row.contains(&Cell::Label(FAILED)) {
                    let name = naming(row);
                    let title = table_title(table);
                    self.failed.push(fill("verdict.line", &[&name, &title]));
                }
            }
        }
    }
}

fn tally(session: &Session, checked: &Checked) -> Tally {
    let mut tally = Tally::default();
    for run in &checked.runs {
        match &run.outcome {
            Ok(tables) => tally.count(tables),
            Err(_) => tally.broken = true,
        }
    }
    if session.fem.enabled && session.verifies() {
        match session.fem.state() {
            State::Done(Ok(analysis)) => match fem_verify::tables(&session.joint, analysis) {
                Ok(tables) => tally.count(&tables),
                Err(_) => tally.broken = true,
            },
            State::Done(Err(_)) => tally.broken = true,
            State::Idle | State::Running { .. } => tally.pending = true,
        }
    }
    tally
}

/// The verdict of the confirmed input; none while no row has a verdict.
pub fn of(session: &Session, checked: &Checked) -> Option<Verdict> {
    let tally = tally(session, checked);
    let total = tally.fulfilled + tally.failed.len();
    if !tally.failed.is_empty() || tally.broken {
        let mut lines = tally.failed.clone();
        if tally.broken {
            lines.push(tr("verdict.broken").to_string());
        }
        let headline = if tally.failed.is_empty() {
            tr("verdict.incomplete").to_string()
        } else {
            let counts = [tally.failed.len().to_string(), total.to_string()];
            fill("verdict.some_failed", &[&counts[0], &counts[1]])
        };
        return Some(Verdict {
            outcome: Outcome::Failed,
            headline,
            lines,
        });
    }
    if tally.pending {
        let headline = tr("verdict.pending").to_string();
        return Some(Verdict {
            outcome: Outcome::Pending,
            headline,
            lines: Vec::new(),
        });
    }
    (total > 0).then(|| Verdict {
        outcome: Outcome::Passed,
        headline: fill("verdict.all_fulfilled", &[&total.to_string()]),
        lines: Vec::new(),
    })
}
