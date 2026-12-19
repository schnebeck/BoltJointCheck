// BoltJointCheck - crates/bjc-app/src/verified.rs
// The single-bolt verifications of the session, whatever delivers the loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::single::{verify_all, verify_supplied, Verification};
use bjc_core::calc::CalcKind;
use bjc_core::coverage::covered;
use bjc_core::model::Joint;
use bjc_core::table::ResultTable;

use crate::fem_run::State;
use crate::fem_verify;
use crate::session::{Checked, Session};
use crate::standing::Control;
use crate::verdict::{short_rows, CHECKS};

/// One verification for every fastener type in use; none while the
/// verification is switched off, unfinished or without a result.
pub fn verifications(session: &Session) -> Vec<Verification> {
    let joint = &session.joint;
    if !session.verifies() {
        return Vec::new();
    }
    if !session.fem.enabled {
        return verify_all(joint).unwrap_or_default();
    }
    let State::Done(Ok(analysis)) = session.fem.state() else {
        return Vec::new();
    };
    let supplied = fem_verify::supplied(joint, analysis);
    let found = supplied.iter();
    found
        .filter_map(|(kind, loads)| verify_supplied(joint, *kind, loads).ok())
        .collect()
}

/// The tables of the checks, one for every fastener type in use.
pub fn check_tables(session: &Session, checked: &Checked) -> Vec<ResultTable> {
    let runs = checked.runs.iter();
    let outcomes = runs.filter_map(|run| run.outcome.as_ref().ok());
    let mut tables: Vec<ResultTable> = outcomes.flatten().cloned().collect();
    if session.fem.enabled && session.verifies() {
        if let State::Done(Ok(analysis)) = session.fem.state() {
            let found = fem_verify::tables(&session.joint, analysis);
            tables.extend(found.unwrap_or_default());
        }
    }
    tables.retain(|table| table.title == CHECKS);
    tables
}

/// The tables of the checks with the loads of the model calculation; none
/// where it gives no result or does not cover the joint.
pub fn control_tables(joint: &Joint) -> Option<Vec<ResultTable>> {
    if !covered(joint) {
        return None;
    }
    let mut tables = CalcKind::SingleBolt.run(joint).ok()?;
    tables.retain(|table| table.title == CHECKS);
    Some(tables)
}

/// What the control calculation of the confirmed input says.
pub fn control(checked: &Checked) -> Control {
    let Some(tables) = &checked.control else {
        return Control::Missing;
    };
    let short = short_rows(tables);
    if short.is_empty() {
        Control::Holds
    } else {
        Control::Differs(short)
    }
}
