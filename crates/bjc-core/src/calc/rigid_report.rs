// BoltJointCheck - crates/bjc-core/src/calc/rigid_report.rs
// Result tables of the rigid body calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::rigid::{distribute, BoltLoad, Resultant};
use super::row_shear::row_shear;
use super::single::reversal::reverses;
use super::CalcError;
use crate::model::{Bolt, Joint};
use crate::table::{Cell, Column, ResultTable};

/// Moments are stored in N mm and reported in N m.
const NMM_PER_NM: f64 = 1000.0;
/// Column of the lower axial load, beside the upper one.
const LOWER_COLUMN: usize = 4;

pub fn tables(joint: &Joint) -> Result<Vec<ResultTable>, CalcError> {
    let (total, loads) = distribute(joint)?;
    // About the edges the lower loads are no share of the upper ones.
    let lower = joint.assembly.tilt_edge && reverses(joint.assembly.load_ratio);
    let mut tables = vec![
        bolt_table(&joint.bolts(), &loads, lower),
        extremes_table(&joint.bolts(), &loads),
        resultant_table(&total),
    ];
    tables.extend(row_table(joint, &total));
    Ok(tables)
}

/// Pitch and transverse stiffness ratio of a bolt row that shares the
/// transverse force unevenly, VDI 2230 Blatt 2, Eq. (67).
fn row_table(joint: &Joint, total: &Resultant) -> Option<ResultTable> {
    if !joint.assembly.row_shear {
        return None;
    }
    let row = row_shear(joint, total.centroid)?;
    let largest = row.shares.iter().copied().fold(0.0, f64::max);
    Some(ResultTable {
        title: "table.row_shear",
        subject: String::new(),
        columns: vec![
            Column::text("col.quantity"),
            Column::number("col.value", "", 3),
            Column::text("col.unit"),
        ],
        rows: vec![
            label_row("sym.row_pitch", row.pitch, "mm"),
            label_row("sym.row_ratio", row.ratio, ""),
            label_row("sym.row_largest", largest, ""),
        ],
    })
}

fn label_row(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

fn quantity_row(symbol: &str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::text(symbol), Cell::Number(value), Cell::text(unit)]
}

fn resultant_table(total: &Resultant) -> ResultTable {
    let [mx, my, mz] = total.moment.map(|moment| moment / NMM_PER_NM);
    let mut table = ResultTable {
        title: "table.resultant",
        subject: String::new(),
        columns: vec![
            Column::text("col.quantity"),
            Column::number("col.value", "", 1),
            Column::text("col.unit"),
        ],
        rows: vec![
            quantity_row("x_S", total.centroid[0], "mm"),
            quantity_row("z_S", total.centroid[1], "mm"),
            quantity_row("F_x", total.force[0], "N"),
            quantity_row("F_y", total.force[1], "N"),
            quantity_row("F_z", total.force[2], "N"),
            quantity_row("M_x", mx, "Nm"),
            quantity_row("M_y", my, "Nm"),
            quantity_row("M_z", mz, "Nm"),
        ],
    };
    if total.plate_force != 0.0 {
        table
            .rows
            .push(quantity_row("p A_I", total.plate_force, "N"));
    }
    table
}

/// The loads per bolt; the torque M_Y only when a bolt carries one, the
/// axial load of the lower loads only with `lower`.
fn bolt_table(bolts: &[Bolt], loads: &[BoltLoad], lower: bool) -> ResultTable {
    let twisted = loads.iter().any(|load| load.torque != 0.0);
    let rows = bolts
        .iter()
        .zip(loads)
        .map(|(bolt, load)| {
            let mut row = vec![
                Cell::text(&bolt.name),
                Cell::Number(bolt.x),
                Cell::Number(bolt.z),
                Cell::Number(load.axial),
                Cell::Number(load.shear[0]),
                Cell::Number(load.shear[1]),
                Cell::Number(load.shear_magnitude()),
            ];
            if lower {
                row.insert(LOWER_COLUMN, Cell::Number(load.axial_lower));
            }
            if twisted {
                row.push(Cell::Number(load.torque / NMM_PER_NM));
            }
            row
        })
        .collect();
    let mut columns = vec![
        Column::text("col.bolt"),
        Column::number("col.x", "mm", 1),
        Column::number("col.z", "mm", 1),
        Column::number("col.axial", "N", 1),
        Column::number("col.shear_x", "N", 1),
        Column::number("col.shear_z", "N", 1),
        Column::number("col.shear", "N", 1),
    ];
    if lower {
        columns.insert(LOWER_COLUMN, Column::number("col.axial_lower", "N", 1));
    }
    if twisted {
        columns.push(Column::number("col.torque", "Nm", 1));
    }
    ResultTable {
        title: "table.bolt_loads",
        subject: String::new(),
        columns,
        rows,
    }
}

/// Row for the bolt with the largest value of `measure`.
fn extreme_row(
    symbol: &str,
    bolts: &[Bolt],
    loads: &[BoltLoad],
    measure: fn(&BoltLoad) -> f64,
) -> Option<Vec<Cell>> {
    let (bolt, load) = bolts
        .iter()
        .zip(loads)
        .max_by(|a, b| measure(a.1).total_cmp(&measure(b.1)))?;
    Some(vec![
        Cell::text(symbol),
        Cell::text(&bolt.name),
        Cell::Number(measure(load)),
    ])
}

fn extremes_table(bolts: &[Bolt], loads: &[BoltLoad]) -> ResultTable {
    let rows = [
        extreme_row("F_Amax", bolts, loads, |load| load.axial),
        extreme_row("F_qmax", bolts, loads, BoltLoad::shear_magnitude),
    ]
    .into_iter()
    .flatten()
    .collect();
    ResultTable {
        title: "table.extremes",
        subject: String::new(),
        columns: vec![
            Column::text("col.quantity"),
            Column::text("col.bolt"),
            Column::number("col.value", "N", 1),
        ],
        rows,
    }
}
