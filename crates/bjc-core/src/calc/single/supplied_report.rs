// BoltJointCheck - crates/bjc-core/src/calc/single/supplied_report.rs
// Result tables of the single-bolt verification with bolt loads from a model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tables follow the steps of VDI 2230 Blatt 2:2014-12, 7.4. Steps
//! that need what the model does not deliver carry the remark that they
//! are not evaluated.

use super::supplied::{Slip, Supplied, Taken, OPENED_LIMIT};
use super::supplied_table::taken_table;
use super::{
    report, report_bearing, report_checks, report_countersunk, report_engagement, report_shear,
    verify_supplied,
};
use crate::calc::CalcError;
use crate::model::Joint;
use crate::table::{Cell, ResultTable};

pub(super) const PERCENT: f64 = 100.0;

fn remark(step: &str, key: &'static str, remark: &'static str) -> Vec<Cell> {
    vec![
        Cell::text(step),
        Cell::Label(key),
        Cell::Label(remark),
        Cell::text(""),
        Cell::text(""),
    ]
}

/// Row of R9 where the alternating stress is not evaluated.
pub(super) fn fatigue_row() -> Vec<Cell> {
    remark("R9", "sym.fatigue_safety", "verdict.second_case")
}

/// Row of R9 for a stainless steel bolt without a fatigue limit.
pub(super) fn stainless_fatigue_row() -> Vec<Cell> {
    remark("R9", "sym.fatigue_safety", "verdict.no_fatigue_limit")
}

/// Row of R2 for lifting off: the share of the interface that the working
/// loads open; none for the loads of the model calculation.
pub(super) fn opened_row(taken: Option<&Taken>) -> Option<Vec<Cell>> {
    let taken = taken?;
    let Some(opened) = taken.opened else {
        return Some(remark("R2", "sym.opened_share", "verdict.not_evaluated"));
    };
    let result = if opened <= OPENED_LIMIT {
        report_checks::verdict(true)
    } else {
        Cell::Label("verdict.partly_open")
    };
    Some(vec![
        Cell::text("R2"),
        Cell::Label("sym.opened_share"),
        Cell::Number(PERCENT * opened),
        Cell::text("%"),
        result,
    ])
}

/// Rows of R2 and R12 from the model.
pub(super) fn clamp_rows(taken: &Taken, required: f64) -> Vec<Vec<Cell>> {
    let mut rows = Vec::new();
    let open = |residual: f64| residual <= taken.clamp_open;
    let opens = taken.residual.is_some_and(|(_, residual)| open(residual));
    if taken.clamp_required > 0.0 || opens {
        rows.push(match taken.residual {
            Some((_, residual)) => vec![
                Cell::text("R2"),
                Cell::Label("sym.clamp_residual_min"),
                Cell::Number(residual),
                Cell::text("N"),
                report_checks::verdict(residual >= taken.clamp_required && !open(residual)),
            ],
            None => remark("R2", "sym.clamp_required", "verdict.not_evaluated"),
        });
    }
    let model = taken.slip_model.filter(|_| taken.slip != Slip::NoLoad);
    match taken.slip {
        Slip::NoLoad => rows.push(remark("R12", "sym.slip_global", "verdict.no_load")),
        // The safety at the bolts covers what Eq. (94) leaves open.
        Slip::Open if model.is_some() => {}
        Slip::Open => rows.push(remark("R12", "sym.slip_global", "verdict.not_evaluated")),
        Slip::Safety(safety) => rows.push(vec![
            Cell::text("R12"),
            Cell::Label("sym.slip_global"),
            Cell::Number(safety),
            Cell::text(""),
            report_checks::slip_verdict(safety, required),
        ]),
    }
    if let Some((_, safety)) = model {
        rows.push(vec![
            Cell::text("R12"),
            Cell::Label("sym.slip_safety"),
            Cell::Number(safety),
            Cell::text(""),
            report_checks::slip_verdict(safety, required),
        ]);
    }
    rows
}

/// The tables of the verification of every fastener type in `supplied`,
/// each with the index of its type. With more than one type each table
/// names its type as subject.
pub fn tables(
    joint: &Joint,
    supplied: &[(usize, Supplied)],
) -> Result<Vec<ResultTable>, CalcError> {
    let several = supplied.len() > 1;
    let mut tables = Vec::new();
    for (kind, loads) in supplied {
        let result = verify_supplied(joint, *kind, loads)?;
        let taken = result.taken.ok_or(CalcError::NoBolts)?;
        let fastener = &joint.fasteners[*kind];
        let label = joint.fastener_label(*kind);
        let subject = if several { label.as_str() } else { "" };
        let mut bolts = joint.bolts();
        bolts.retain(|bolt| bolt.fastener == *kind);
        let mut found = vec![
            report_checks::table(&result, &bolts, &fastener.nut),
            report_bearing::table(&result.checks.bearings),
        ];
        found.extend(report_shear::table(&result, &bolts, joint));
        if let Some(engagement) = &result.checks.engagement {
            found.push(report_engagement::table(engagement));
        }
        found.push(taken_table(
            &taken,
            &bolts,
            &result.preload,
            result.checks.additional_load,
        ));
        found.push(report::resilience_table(&result));
        found.extend(report_countersunk::table(&result, fastener, joint));
        tables.extend(found.into_iter().map(|table| table.about(subject)));
    }
    Ok(tables)
}
