// BoltJointCheck - crates/bjc-app/src/verdict.rs
// The overall verdict of the verification, for the window and the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every verification row of the result tables ends in the label
//! `verdict.fulfilled` or `verdict.failed`, or `verdict.below_required` for
//! a safety that holds but stays under the value the user requires. The
//! verdict counts them over all calculations, the one with the loads of
//! the finite element method included. It is passed when every row holds,
//! warned with those rows named when some stay under the required value,
//! warned as well while a check in service lacks a strength at the
//! operating temperature, failed with the failing rows named when one does
//! not hold, and failed as well when a calculation broke off. Rows without
//! a verdict, such as those without a load, do not count. The table of the
//! checks holds every check once; the rows of the other tables name the
//! places that fail and are not counted again.

use bjc_core::coverage::limits;
use bjc_core::table::{Cell, ResultTable};

use crate::fem_run::State;
use crate::fem_verify;
use crate::i18n::{fill, tr};
use crate::proofs;
use crate::session::{Checked, Session};
use crate::standing;
use crate::texts::{cell_text, table_title};
use crate::verified;

pub const FULFILLED: &str = "verdict.fulfilled";
pub const FAILED: &str = "verdict.failed";
pub const WARNED: &str = "verdict.below_required";
/// The working loads open a part of the interface.
pub const PARTLY_OPEN: &str = "verdict.partly_open";
/// A check in service lacks a strength at the operating temperature.
pub const UNPROVEN: &str = "verdict.unproven";
/// Start of the keys of this section, which also state why a step has no value.
pub const SECTION: &str = "verdict.";
/// Title of the table that holds every check once.
pub const CHECKS: &str = "table.checks";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Passed,
    /// Every row holds, but some stay under the required safety.
    Warned,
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
    /// Why the program shows no more than that for the loads of the finite
    /// element model.
    pub details: Vec<String>,
    /// Number of checks with a verdict.
    pub checks: usize,
    /// Number of those that ask for a judgement.
    pub warned: usize,
}

/// Whether a cell asks for a judgement although the row does not fail.
pub fn is_warning(cell: &Cell) -> bool {
    matches!(cell, Cell::Label(key) if [WARNED, PARTLY_OPEN, UNPROVEN].contains(key))
}

/// Whether a cell tells the outcome of its row.
fn is_outcome(cell: &Cell) -> bool {
    matches!(cell, Cell::Label(key) if [FULFILLED, FAILED].contains(key)) || is_warning(cell)
}

/// The texts that name a row: its cells up to the first number or up to
/// the outcome, such as the step and the quantity or the face of a bearing.
fn naming(row: &[Cell]) -> String {
    let leading = row
        .iter()
        .take_while(|cell| !matches!(cell, Cell::Number(_)) && !is_outcome(cell));
    let texts = leading.map(|cell| cell_text(cell, 0));
    let named: Vec<String> = texts.filter(|text| !text.is_empty()).collect();
    named.join(" ")
}

/// The check of a row with the table it stands in. The checks of a joint
/// with one fastener type stand in one table, which needs no name.
fn located(row: &[Cell], table: &ResultTable) -> String {
    if table.title == CHECKS && table.subject.is_empty() {
        return naming(row);
    }
    fill("verdict.line", &[&naming(row), &table_title(table)])
}

#[derive(Default)]
struct Tally {
    fulfilled: usize,
    failed_count: usize,
    warned_count: usize,
    /// Step, quantity and table of each failing row.
    failed: Vec<String>,
    /// Step, quantity and table of each row under the required safety.
    warned: Vec<String>,
    /// A row reports that the working loads open the interface.
    opened: bool,
    /// Number of the checks that lack a strength.
    unproven: usize,
    broken: bool,
    pending: bool,
}

impl Tally {
    fn count(&mut self, tables: &[ResultTable]) {
        for table in tables {
            let count = usize::from(table.title == CHECKS);
            for row in &table.rows {
                if row.contains(&Cell::Label(FULFILLED)) {
                    self.fulfilled += count;
                }
                let line = || located(row, table);
                if row.contains(&Cell::Label(FAILED)) {
                    self.failed_count += count;
                    self.failed.push(line());
                }
                self.opened |= row.contains(&Cell::Label(PARTLY_OPEN));
                if row.contains(&Cell::Label(UNPROVEN)) {
                    self.unproven += count;
                }
                if row.iter().any(is_warning) {
                    self.warned_count += count;
                    self.warned.push(line());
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
                Ok(tables) => {
                    let only = verified::control_only(checked, &tables);
                    tally.fulfilled += verified::held_rows(&only);
                    tally.count(&tables);
                }
                Err(_) => tally.broken = true,
            },
            State::Done(Err(_)) => tally.broken = true,
            State::Idle | State::Running { .. } => tally.pending = true,
        }
    }
    tally
}

/// The verdict of the confirmed input; none while no row has a verdict.
/// With the loads of the finite element model it says no more than the
/// program can show for them, see `standing`.
pub fn of(session: &Session, checked: &Checked) -> Option<Verdict> {
    let found = counted(session, checked)?;
    if !session.fem.enabled || !session.verifies() {
        return Some(found);
    }
    let limits = limits(&session.joint);
    let control = verified::control(checked);
    Some(standing::judge(
        found,
        &limits,
        &control,
        &proofs::of(session),
    ))
}

/// The rows that fail or stay under the required safety.
pub fn short_rows(tables: &[ResultTable]) -> Vec<String> {
    let mut tally = Tally::default();
    tally.count(tables);
    tally.failed.extend(tally.warned);
    tally.failed
}

/// The verdict that follows from the rows alone.
fn counted(session: &Session, checked: &Checked) -> Option<Verdict> {
    let tally = tally(session, checked);
    let total = tally.fulfilled + tally.warned_count + tally.failed_count;
    if !tally.failed.is_empty() || tally.broken {
        let mut lines = tally.failed.clone();
        if tally.broken {
            lines.push(tr("verdict.broken").to_string());
        }
        let headline = if tally.failed.is_empty() {
            tr("verdict.incomplete").to_string()
        } else {
            let counts = [tally.failed_count.to_string(), total.to_string()];
            fill("verdict.some_failed", &[&counts[0], &counts[1]])
        };
        return Some(Verdict {
            outcome: Outcome::Failed,
            headline,
            lines,
            details: Vec::new(),
            checks: total,
            warned: tally.warned_count,
        });
    }
    if tally.pending {
        let headline = tr("verdict.pending").to_string();
        return Some(Verdict {
            outcome: Outcome::Pending,
            headline,
            lines: Vec::new(),
            details: Vec::new(),
            checks: total,
            warned: tally.warned_count,
        });
    }
    if !tally.warned.is_empty() {
        let counts = [tally.warned_count.to_string(), total.to_string()];
        let mut lines = tally.warned;
        let headline = if tally.unproven > 0 {
            lines.push(tr("verdict.unproven_next").to_string());
            let open = tally.unproven.to_string();
            fill("verdict.some_unproven", &[&open, &counts[1]])
        } else if tally.opened {
            lines.push(tr("verdict.opened_limit").to_string());
            tr("verdict.some_opened").to_string()
        } else {
            fill("verdict.some_warned", &[&counts[0], &counts[1]])
        };
        return Some(Verdict {
            outcome: Outcome::Warned,
            headline,
            lines,
            details: Vec::new(),
            checks: total,
            warned: tally.warned_count,
        });
    }
    (total > 0).then(|| Verdict {
        outcome: Outcome::Passed,
        headline: fill("verdict.all_fulfilled", &[&total.to_string()]),
        lines: Vec::new(),
        details: Vec::new(),
        checks: total,
        warned: 0,
    })
}
