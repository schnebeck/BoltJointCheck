// BoltJointCheck - crates/bjc-core/src/calc/single/report_bearing.rs
// Result table of the surface pressures, one row per bearing surface.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::bearing::Bearing;
use super::report_checks::verdict;
use crate::table::{Cell, Column, ResultTable};

const UNIT_STRESS: &str = "MPa";

fn row(bearing: &Bearing) -> Vec<Cell> {
    vec![
        Cell::Label(bearing.face.key()),
        Cell::Number(bearing.area),
        Cell::Number(bearing.pressure_assembly),
        Cell::Number(bearing.pressure_working),
        Cell::Number(bearing.limit),
        Cell::Number(bearing.safety),
        verdict(bearing.safety >= 1.0),
    ]
}

pub fn table(bearings: &[Bearing]) -> ResultTable {
    ResultTable {
        title: "table.bearings",
        subject: String::new(),
        columns: vec![
            Column::text("col.face"),
            Column::number("col.bearing_area", "mm^2", 1),
            Column::number("col.pressure_assembly", UNIT_STRESS, 1),
            Column::number("col.pressure_working", UNIT_STRESS, 1),
            Column::number("col.limit_pressure", UNIT_STRESS, 0),
            Column::number("col.pressure_safety", "", 2),
            Column::text("col.result"),
        ],
        rows: bearings.iter().map(row).collect(),
    }
}
