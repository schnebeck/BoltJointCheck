// BoltJointCheck - crates/bjc-app/src/bedded_note.rs
// Remark on a bolt row whose flange loads a bolt more than the rigid one.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The single-bolt verification takes the axial loads of the rigid body
//! mechanics. Where the elastic flange pulls harder at a bolt than the
//! largest of these loads, that verification does not cover the bolt.

use bjc_core::table::{Cell, Column, ResultTable};

use crate::i18n::fill;
use crate::texts::format_number;

const N_PER_KN: f64 = 1000.0;
/// Share by which the loads of both ways differ without a remark.
const TOLERANCE: f64 = 0.02;

fn place(table: &ResultTable, key: &str) -> Option<usize> {
    let is_named = |column: &Column| column.key == key;
    table.columns.iter().position(is_named)
}

/// Name and load of the bolt with the largest pull in the column `key`.
fn hardest<'a>(table: &'a ResultTable, key: &str) -> Option<(&'a Cell, f64)> {
    let column = place(table, key)?;
    let loads = table.rows.iter().filter_map(|row| match row.get(column) {
        Some(Cell::Number(load)) => Some((row.first()?, *load)),
        _ => None,
    });
    loads.max_by(|one, other| one.1.total_cmp(&other.1))
}

/// The remark for the tables of a bolt row, none where the rigid body
/// mechanics gives the larger pull.
pub fn note(tables: &[ResultTable]) -> Option<String> {
    let table = tables
        .iter()
        .find(|table| table.title == "table.bedded_loads")?;
    let (bolt, bedded) = hardest(table, "col.axial_bedded")?;
    let (_, rigid) = hardest(table, "col.axial_rigid")?;
    if bedded <= 0.0 || bedded <= rigid.max(0.0) * (1.0 + TOLERANCE) {
        return None;
    }
    let Cell::Text(name) = bolt else {
        return None;
    };
    let loads = [bedded, rigid].map(|load| format_number(load / N_PER_KN, 2));
    Some(fill("bedded.above_rigid", &[name, &loads[0], &loads[1]]))
}
