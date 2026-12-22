// BoltJointCheck - crates/bjc-core/src/calc/single/report_shear.rs
// Result rows and table of shearing and hole bearing after slipping (R12).
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::report_checks::{unproven, verdict};
use super::shear::{Shear, SHEAR_SAFETY_REQUIRED};
use super::Verification;
use crate::model::{Bolt, Joint};
use crate::table::{Cell, Column, ResultTable};

const UNIT_STRESS: &str = "MPa";
const STEP: &str = "R12";

fn safety_row(key: &'static str, value: f64, required: f64) -> Vec<Cell> {
    vec![
        Cell::text(STEP),
        Cell::Label(key),
        Cell::Number(value),
        Cell::text(""),
        verdict(value >= required),
    ]
}

/// Verdict rows of the table of the checks: S_A and S_L.
pub(super) fn rows(result: &Verification) -> Vec<Vec<Cell>> {
    let Some(shear) = &result.checks.shear else {
        return Vec::new();
    };
    let mut rows = vec![safety_row(
        "sym.shear_safety",
        shear.safety,
        SHEAR_SAFETY_REQUIRED,
    )];
    if let Some(value) = shear.interaction {
        rows.push(vec![
            Cell::text(STEP),
            Cell::Label("sym.shear_interaction"),
            Cell::Number(value),
            Cell::text(""),
            verdict(value <= 1.0),
        ]);
    }
    if let Some(bearing) = &shear.bearing {
        rows.push(safety_row("sym.hole_safety", bearing.safety, 1.0));
    }
    rows.extend(unproven(STEP, "sym.hole_needed", shear.unproven_proof));
    rows
}

fn quantity(key: &'static str, value: Cell, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), value, Cell::text(unit)]
}

fn shear_rows(shear: &Shear, bolts: &[Bolt], joint: &Joint) -> Vec<Vec<Cell>> {
    let mut rows = vec![
        quantity("sym.shear_bolt", Cell::text(&bolts[shear.bolt].name), ""),
        quantity("sym.shear_load", Cell::Number(shear.load), "N"),
        quantity("sym.shear_diameter", Cell::Number(shear.diameter), "mm"),
        quantity("sym.shear_planes", Cell::Number(shear.planes as f64), ""),
        quantity("sym.shear_area", Cell::Number(shear.area), "mm^2"),
        quantity("sym.shear_stress", Cell::Number(shear.stress), UNIT_STRESS),
        quantity(
            "sym.shear_strength",
            Cell::Number(shear.strength),
            UNIT_STRESS,
        ),
    ];
    if shear.reduction < 1.0 {
        let value = Cell::Number(shear.reduction);
        rows.push(quantity("sym.shear_reduction", value, ""));
    }
    rows.push(quantity("sym.shear_safety", Cell::Number(shear.safety), ""));
    if let Some(value) = shear.interaction {
        rows.push(quantity("sym.shear_interaction", Cell::Number(value), ""));
    }
    if let Some(bearing) = &shear.bearing {
        let body = &joint.bodies[bearing.body].name;
        rows.extend([
            quantity("sym.hole_body", Cell::text(body), ""),
            quantity("sym.hole_length", Cell::Number(bearing.thickness), "mm"),
            quantity(
                "sym.hole_proof",
                Cell::Number(bearing.proof_stress),
                UNIT_STRESS,
            ),
            quantity("sym.hole_factor", Cell::Number(bearing.factor), ""),
            quantity("sym.hole_safety", Cell::Number(bearing.safety), ""),
        ]);
    }
    rows
}

/// Table of the values of shearing and hole bearing; none without a
/// transverse load.
pub(super) fn table(result: &Verification, bolts: &[Bolt], joint: &Joint) -> Option<ResultTable> {
    let shear = result.checks.shear.as_ref()?;
    Some(ResultTable {
        title: "table.shear",
        subject: String::new(),
        columns: vec![
            Column::text("col.quantity"),
            Column::number("col.value", "", 2),
            Column::text("col.unit"),
        ],
        rows: shear_rows(shear, bolts, joint),
    })
}
