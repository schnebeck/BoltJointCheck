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

/// p_G in service, or the least one that the surface needs.
fn working_limit(bearing: &Bearing) -> Cell {
    let known = bearing.limit_working.map(Cell::Number);
    known.unwrap_or(Cell::AtLeast(bearing.pressure_working))
}

/// `hot` adds the column of the limiting pressures in service.
fn row(bearing: &Bearing, hot: bool) -> Vec<Cell> {
    let found = match bearing.unproven() {
        Some(_) => Cell::Label("verdict.unproven"),
        None => verdict(bearing.safety >= 1.0),
    };
    let mut cells = vec![
        Cell::Label(bearing.face.key()),
        Cell::Number(bearing.area),
        Cell::Number(bearing.pressure_assembly),
        Cell::Number(bearing.pressure_working),
        Cell::Number(bearing.limit),
    ];
    cells.extend(hot.then(|| working_limit(bearing)));
    cells.extend([Cell::Number(bearing.safety), found]);
    cells
}

pub fn table(bearings: &[Bearing]) -> ResultTable {
    let hot = bearings
        .iter()
        .any(|bearing| bearing.limit_working != Some(bearing.limit));
    let mut columns = vec![
        Column::text("col.face"),
        Column::number("col.bearing_area", "mm^2", 1),
        Column::number("col.pressure_assembly", UNIT_STRESS, 1),
        Column::number("col.pressure_working", UNIT_STRESS, 1),
        Column::number("col.limit_pressure", UNIT_STRESS, 0),
    ];
    let service = Column::number("col.limit_pressure_hot", UNIT_STRESS, 0);
    columns.extend(hot.then_some(service));
    columns.extend([
        Column::number("col.pressure_safety", "", 2),
        Column::text("col.result"),
    ]);
    ResultTable {
        title: "table.bearings",
        subject: String::new(),
        columns,
        rows: bearings.iter().map(|bearing| row(bearing, hot)).collect(),
    }
}
