// BoltJointCheck - crates/bjc-app/src/mesh_change.rs
// Compares the checks of two meshes of the same joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::table::{Cell, ResultTable};

use crate::texts::cell_text;
use crate::verdict::CHECKS;
use crate::verified::judged;

const OPENED: Cell = Cell::Label("sym.opened_share");
/// Places of quantity, value, bound and verdict in a row of the checks.
const QUANTITY: usize = 1;
const VALUE: usize = 2;
const BOUND: usize = 3;
const VERDICT: usize = 5;

/// The larger one of two deviations; one that is no number stays.
pub fn worse(one: f64, other: f64) -> f64 {
    if one.is_nan() || other <= one {
        one
    } else {
        other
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
