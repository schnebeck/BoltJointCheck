// BoltJointCheck - crates/bjc-core/src/calc/single/report_parts.rs
// Rows of the checks on head, nut, slipping and fatigue strength.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::checks::Checks;
use super::fatigue::Fatigue;
use super::report_checks::{check, safety, slip_verdict, verdict};
use super::{supplied_report, Verification};
use crate::fittings::Nut;
use crate::model::Bolt;
use crate::table::Cell;

const UNIT_STRESS: &str = "MPa";

/// The head of a countersunk bolt and R11: the nut or the engaged thread.
pub(super) fn strength_rows(checks: &Checks, nut: &Nut) -> Vec<Vec<Cell>> {
    let mut rows = Vec::new();
    if let Some(capacity) = &checks.head_capacity {
        let safety = capacity.safety;
        rows.push(check(
            "ISO 10642",
            "sym.head_safety",
            safety,
            "",
            Some(safety >= 1.0),
        ));
    }
    if let Some(carries) = checks.nut_carries {
        rows.push(vec![
            Cell::text("R11"),
            Cell::Label("sym.nut_class"),
            Cell::text(nut.class.designation()),
            Cell::text(""),
            verdict(carries),
        ]);
    }
    if let Some(engagement) = &checks.engagement {
        let fulfilled = engagement.fulfilled();
        rows.push(match engagement.required {
            Some(required) => check(
                "R11",
                "sym.engagement_ratio",
                engagement.available / required,
                "",
                Some(fulfilled),
            ),
            None => vec![
                Cell::text("R11"),
                Cell::Label("sym.engagement_ratio"),
                Cell::Label("engagement.outside"),
                Cell::text(""),
                verdict(false),
            ],
        });
    }
    rows
}

/// R12: the safety against slipping, the one that is asked for and the
/// bolt that decides.
pub(super) fn slip_rows(result: &Verification, bolts: &[Bolt]) -> Vec<Vec<Cell>> {
    let checks = &result.checks;
    let mut rows = Vec::new();
    let required = checks.slip_required;
    match &result.taken {
        Some(taken) => rows.extend(supplied_report::clamp_rows(taken, required)),
        None => rows.push(match checks.slip {
            Some((_, value)) => vec![
                Cell::text("R12"),
                Cell::Label("sym.slip_safety"),
                Cell::Number(value),
                Cell::text(""),
                slip_verdict(value, required),
            ],
            None => safety("R12", "sym.slip_safety", None, |_| true),
        }),
    }
    let slip_found = rows
        .last()
        .is_some_and(|row| row.iter().any(|cell| matches!(cell, Cell::Number(_))));
    if slip_found {
        rows.push(vec![
            Cell::text("R12"),
            Cell::Label("sym.slip_required"),
            Cell::Number(required),
            Cell::text(""),
            Cell::text(""),
        ]);
    }
    if let Some((index, _)) = checks.slip {
        rows.push(vec![
            Cell::text("R12"),
            Cell::Label("sym.slip_bolt"),
            Cell::text(&bolts[index].name),
            Cell::text(""),
            Cell::text(""),
        ]);
    }
    rows
}

/// sigma_ASV, and for a thread rolled after heat treatment F_Sm / F_0,2min
/// and sigma_ASG, and for finite life N_Z and the strength of finite life.
pub(super) fn fatigue_rows(found: &Fatigue) -> Vec<Vec<Cell>> {
    let mut rows = vec![check(
        "R9",
        "sym.fatigue_limit",
        found.before,
        UNIT_STRESS,
        None,
    )];
    if let (Some(ratio), Some(after)) = (found.mean_ratio, found.after) {
        rows.push(check("R9", "sym.mean_load_ratio", ratio, "", None));
        rows.push(check(
            "R9",
            "sym.fatigue_limit_after",
            after,
            UNIT_STRESS,
            None,
        ));
    }
    if let Some(cycles) = found.cycles {
        let key = match found.after {
            Some(_) => "sym.fatigue_finite_after",
            None => "sym.fatigue_finite",
        };
        rows.push(check("R9", "sym.load_cycles", cycles, "", None));
        rows.push(check("R9", key, found.strength, UNIT_STRESS, None));
    }
    rows
}
