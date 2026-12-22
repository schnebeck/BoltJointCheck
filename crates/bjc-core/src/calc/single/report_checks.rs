// BoltJointCheck - crates/bjc-core/src/calc/single/report_checks.rs
// Result table of the verifications R7 to R12 of a bolting point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    report_bounds, report_eccentric, report_parts, report_shear, report_yielding, span,
    supplied_report, Verification,
};
use crate::fittings::Nut;
use crate::model::Bolt;
use crate::table::{Cell, Column, ResultTable};

const UNIT_STRESS: &str = "MPa";

pub(super) fn verdict(fulfilled: bool) -> Cell {
    if fulfilled {
        Cell::Label("verdict.fulfilled")
    } else {
        Cell::Label("verdict.failed")
    }
}

/// Verdict of a safety against slipping: failed up to 1 (R12/4), below the
/// required S_G,erf when it lies under that value, fulfilled from there.
pub(super) fn slip_verdict(safety: f64, required: f64) -> Cell {
    if safety <= 1.0 {
        verdict(false)
    } else if safety < required {
        Cell::Label("verdict.below_required")
    } else {
        verdict(true)
    }
}

/// A check in service without a strength at the operating temperature: the
/// least strength it needs in place of a verdict on it.
pub(super) fn unproven(step: &str, key: &'static str, needed: Option<f64>) -> Option<Vec<Cell>> {
    needed.map(|value| {
        vec![
            Cell::text(step),
            Cell::Label(key),
            Cell::Number(value),
            Cell::text(UNIT_STRESS),
            Cell::Label("verdict.unproven"),
        ]
    })
}

/// Row of a verification: step of the standard, quantity, value, unit, verdict.
pub(super) fn check(
    step: &str,
    key: &'static str,
    value: f64,
    unit: &str,
    fulfilled: Option<bool>,
) -> Vec<Cell> {
    vec![
        Cell::text(step),
        Cell::Label(key),
        Cell::Number(value),
        Cell::text(unit),
        fulfilled.map_or(Cell::text(""), verdict),
    ]
}

pub(super) fn safety(
    step: &str,
    key: &'static str,
    value: Option<f64>,
    limit_reached: fn(f64) -> bool,
) -> Vec<Cell> {
    match value {
        Some(value) => check(step, key, value, "", Some(limit_reached(value))),
        None => vec![
            Cell::text(step),
            Cell::Label(key),
            Cell::Label("verdict.no_load"),
            Cell::text(""),
            Cell::text(""),
        ],
    }
}

/// `bolts` are the bolts of the verified fastener type, `nut` is its nut.
pub(super) fn table(result: &Verification, bolts: &[Bolt], nut: &Nut) -> ResultTable {
    let preload = &result.preload;
    let checks = &result.checks;
    let at_least_one = |value: f64| value >= 1.0;
    let preload_ratio = preload.permitted / preload.required_max;
    // With loads from a model the required preloads of R5 and R6 need the
    // clamp loads of the model; without them R7 has no comparison.
    let mut rows = Vec::new();
    if result.taken.is_none_or(|taken| taken.required.is_some()) {
        rows.push(check(
            "R7",
            "sym.preload_ratio",
            preload_ratio,
            "",
            Some(preload_ratio >= 1.0),
        ));
    }
    rows.extend(report_eccentric::opening_row(result));
    rows.extend(supplied_report::opened_row(result.taken.as_ref()));
    let fatigue = match &result.taken {
        Some(taken) if !taken.fatigue => supplied_report::fatigue_row(),
        _ if checks.fatigue_limit.is_none() => supplied_report::stainless_fatigue_row(),
        _ => safety(
            "R9",
            "sym.fatigue_safety",
            checks.fatigue_safety,
            at_least_one,
        ),
    };
    rows.extend(report_yielding::rows(result));
    rows.push(check(
        "R9",
        report_eccentric::amplitude_key(result),
        checks.amplitude,
        UNIT_STRESS,
        None,
    ));
    if let Some(found) = &checks.fatigue {
        rows.extend(report_parts::fatigue_rows(found));
    }
    rows.push(fatigue);
    rows.extend(span::rows(result));
    rows.extend([
        check(
            "R10",
            "sym.pressure_assembly",
            checks.pressure_assembly,
            UNIT_STRESS,
            None,
        ),
        check(
            "R10",
            "sym.pressure_working",
            checks.pressure_working,
            UNIT_STRESS,
            None,
        ),
        safety(
            "R10",
            "sym.pressure_safety",
            Some(checks.pressure_safety),
            at_least_one,
        ),
    ]);
    let needed = checks.pressure_unproven();
    rows.extend(unproven("R10", "sym.pressure_needed", needed));
    rows.extend(report_parts::strength_rows(checks, nut));
    let needed = checks.engagement_unproven;
    rows.extend(unproven("R11", "sym.engagement_needed", needed));
    rows.extend(report_parts::slip_rows(result, bolts));
    rows.extend(report_shear::rows(result));
    let complete = |row: Vec<Cell>| report_bounds::complete(row, result, bolts);
    ResultTable {
        title: "table.checks",
        subject: String::new(),
        columns: vec![
            Column::text("col.step"),
            Column::text("col.quantity"),
            Column::number("col.value", "", 3),
            Column::text("col.required"),
            Column::text("col.unit"),
            Column::text("col.result"),
            Column::text("col.governing"),
        ],
        rows: rows.into_iter().map(complete).collect(),
    }
}
