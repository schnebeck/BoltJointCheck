// BoltJointCheck - crates/bjc-app/src/proofs.rs
// What shows that the bolt loads of the finite element model hold.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Three proofs stand for a joint that only the finite element model
//! covers:
//!
//! - the equilibrium: at a cut through the interface the bolt loads and the
//!   contact stresses carry the working loads;
//! - the mesh: a coarse and a fine mesh give the same verdict in every
//!   check, and no utilisation, the required safety over the safety found,
//!   moves by more than `MESH_LIMIT`. The opened share of the interface
//!   depends on the size of the elements and counts by its verdict alone;
//! - the comparison case: in a reduced joint that VDI 2230 Blatt 1 covers
//!   the axial load of every bolt agrees with the model calculation.
//!
//! A joint inside the model calculation has that as its control and needs
//! the equilibrium alone.

use bjc_core::coverage::covered;
use bjc_core::model::Joint;
use bjc_core::table::{Cell, ResultTable};
use bjc_fem::Analysis;

use crate::evidence::Evidence;
use crate::fem_messages::failure_text;
use crate::fem_run::State;
use crate::fem_verify;
use crate::i18n::{fill, tr};
use crate::session::Session;
use crate::texts::{cell_text, format_number};
use crate::verdict::CHECKS;
use crate::verified::judged;

/// Largest relative difference of force and moment at the cut.
pub const BALANCE_LIMIT: f64 = 0.02;
/// Largest change of a utilisation between the meshes.
pub const MESH_LIMIT: f64 = 0.05;
/// Largest relative difference of an axial load in the comparison case.
pub const CASE_LIMIT: f64 = 0.1;

const PERCENT: f64 = 100.0;
const OPENED: Cell = Cell::Label("sym.opened_share");
/// Places of quantity, value, bound and verdict in a row of the checks.
const QUANTITY: usize = 1;
const VALUE: usize = 2;
const BOUND: usize = 3;
const VERDICT: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    Holds,
    Fails,
    /// The proof gives no answer.
    Missing,
    Pending,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Proof {
    pub name: &'static str,
    pub found: Found,
    /// What was found, in words.
    pub value: String,
    pub allowed: String,
}

impl Proof {
    pub fn line(&self) -> String {
        fill("proof.line", &[self.name, &self.value])
    }
}

fn percent(share: f64, decimals: usize) -> String {
    format_number(PERCENT * share, decimals)
}

/// The larger one of two deviations; one that is no number stays.
fn worse(one: f64, other: f64) -> f64 {
    if one.is_nan() || other <= one {
        one
    } else {
        other
    }
}

fn within(value: f64, limit: f64) -> Found {
    if value <= limit {
        Found::Holds
    } else {
        Found::Fails
    }
}

pub fn balance(analysis: &Analysis) -> Proof {
    let deviation = analysis.balance.map(|balance| balance.deviation);
    let (found, value) = match deviation {
        None => (Found::Missing, tr("proof.no_cut").to_string()),
        Some(share) => {
            let text = fill("proof.balance_value", &[&percent(share, 2)]);
            (within(share, BALANCE_LIMIT), text)
        }
    };
    Proof {
        name: tr("proof.balance"),
        found,
        value,
        allowed: fill("proof.at_most", &[&percent(BALANCE_LIMIT, 0)]),
    }
}

/// The required safety over the safety found; none for a row without both.
fn utilisation(row: &[Cell]) -> Option<f64> {
    if row.get(QUANTITY) == Some(&OPENED) {
        return None;
    }
    match (row.get(VALUE)?, row.get(BOUND)?) {
        (Cell::Number(value), Cell::AtLeast(bound)) if *value > 0.0 => Some(bound / value),
        (Cell::Number(value), Cell::AtMost(bound)) if *bound > 0.0 => Some(value / bound),
        _ => None,
    }
}

/// The judged rows of the checks with the fastener type they belong to.
fn judged_rows(tables: &[ResultTable]) -> Vec<(&str, &[Cell])> {
    let checks = tables.iter().filter(|table| table.title == CHECKS);
    let rows = checks.flat_map(|table| {
        let rows = table.rows.iter().filter(|row| judged(row));
        rows.map(move |row| (table.subject.as_str(), row.as_slice()))
    });
    rows.collect()
}

/// Step and quantity of a row in words.
fn row_name(row: &[Cell]) -> String {
    let leading = row.iter().take(VALUE);
    let texts: Vec<String> = leading.map(|cell| cell_text(cell, 0)).collect();
    texts.join(" ")
}

/// The largest change of a utilisation between two sets of tables, or the
/// check that has another verdict or stands in one of the sets alone.
pub fn mesh_change(one: &[ResultTable], two: &[ResultTable]) -> Result<f64, String> {
    let mut largest = 0.0_f64;
    let mut others = judged_rows(two);
    for (subject, row) in judged_rows(one) {
        let is_twin = |(other_subject, other): &(&str, &[Cell])| {
            *other_subject == subject && other[..VALUE] == row[..VALUE]
        };
        let Some(place) = others.iter().position(is_twin) else {
            return Err(row_name(row));
        };
        let (_, twin) = others.remove(place);
        if twin.get(VERDICT) != row.get(VERDICT) {
            return Err(row_name(row));
        }
        if let (Some(here), Some(there)) = (utilisation(row), utilisation(twin)) {
            largest = worse(largest, (here - there).abs());
        }
    }
    match others.first() {
        Some((_, row)) => Err(row_name(row)),
        None => Ok(largest),
    }
}

/// What a run that gives no analysis says; none with an analysis.
fn unanswered(state: &State, open: bool) -> Option<(Found, String)> {
    match state {
        State::Done(Ok(_)) => None,
        State::Done(Err(failure)) => Some((Found::Missing, failure_text(failure))),
        State::Running { .. } => Some((Found::Pending, tr("proof.running").to_string())),
        State::Idle if open => Some((Found::Pending, tr("proof.waiting").to_string())),
        State::Idle => Some((Found::Missing, tr("proof.cancelled").to_string())),
    }
}

fn mesh(joint: &Joint, analysis: &Analysis, evidence: &Evidence) -> Proof {
    let state = evidence.mesh();
    let answer = || {
        let State::Done(Ok(other)) = &state else {
            return None;
        };
        let here = fem_verify::tables(joint, analysis).ok()?;
        let there = fem_verify::tables(joint, other).ok()?;
        Some(match mesh_change(&here, &there) {
            Ok(change) => {
                let text = fill("proof.mesh_value", &[&percent(change, 1)]);
                (within(change, MESH_LIMIT), text)
            }
            Err(row) => (Found::Fails, fill("proof.mesh_verdict", &[&row])),
        })
    };
    let (found, value) = unanswered(&state, evidence.is_open())
        .or_else(answer)
        .unwrap_or_else(|| (Found::Missing, tr("proof.cancelled").to_string()));
    Proof {
        name: tr("proof.mesh"),
        found,
        value,
        allowed: fill("proof.mesh_allowed", &[&percent(MESH_LIMIT, 0)]),
    }
}

/// The largest relative difference of the axial load of a bolt from `pull`.
pub fn case_deviation(analysis: &Analysis, pull: f64) -> f64 {
    let axial = analysis
        .bolts
        .iter()
        .map(|bolt| bolt.added + bolt.plate_relief);
    axial.map(|load| (load / pull - 1.0).abs()).fold(0.0, worse)
}

fn case(evidence: &Evidence) -> Proof {
    let (found, value) = match evidence.case() {
        None if evidence.is_open() => (Found::Pending, tr("proof.waiting").to_string()),
        None => (Found::Missing, tr("proof.no_case").to_string()),
        Some((state, pull)) => {
            let answer = || {
                let State::Done(Ok(analysis)) = &state else {
                    return None;
                };
                let share = case_deviation(analysis, pull);
                let text = fill("proof.case_value", &[&percent(share, 1)]);
                Some((within(share, CASE_LIMIT), text))
            };
            unanswered(&state, evidence.is_open())
                .or_else(answer)
                .unwrap_or_else(|| (Found::Missing, tr("proof.cancelled").to_string()))
        }
    };
    Proof {
        name: tr("proof.case"),
        found,
        value,
        allowed: fill("proof.at_most", &[&percent(CASE_LIMIT, 0)]),
    }
}

/// The proofs for the result on view; none without one.
pub fn of(session: &Session) -> Vec<Proof> {
    let State::Done(Ok(analysis)) = session.fem.state() else {
        return Vec::new();
    };
    let mut found = vec![balance(analysis)];
    if !covered(&session.joint) {
        found.push(mesh(&session.joint, analysis, &session.evidence));
        found.push(case(&session.evidence));
    }
    found
}
