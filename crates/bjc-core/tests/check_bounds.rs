// BoltJointCheck - crates/bjc-core/tests/check_bounds.rs
// The required value beside a check agrees with its verdict.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::CalcKind;
use bjc_core::model::Joint;
use bjc_core::table::{Cell, ResultTable};

const VALUE: usize = 2;
const REQUIRED: usize = 3;
const RESULT: usize = 5;

fn checks(joint: &Joint) -> ResultTable {
    let tables = CalcKind::SingleBolt.run(joint).expect("verification");
    let found = tables
        .into_iter()
        .find(|table| table.title == "table.checks");
    found.expect("table of the checks")
}

/// Compares every verdict with the value and the bound; returns the count.
fn compare(joint: &Joint) -> usize {
    let mut compared = 0;
    for row in &checks(joint).rows {
        let holds = match (&row[VALUE], &row[REQUIRED]) {
            (Cell::Number(value), Cell::AtLeast(least)) => value >= least,
            (Cell::Number(value), Cell::AtMost(most)) => value <= most,
            _ => continue,
        };
        let fulfilled = row[RESULT] == Cell::Label("verdict.fulfilled");
        assert_eq!(holds, fulfilled, "{row:?}");
        compared += 1;
    }
    compared
}

#[test]
fn bound_and_verdict_agree_over_a_range_of_loads() {
    for share in [0.1, 0.5, 1.0, 2.0, 5.0, 20.0, 80.0] {
        let mut joint = Joint::example();
        for load in &mut joint.loads {
            load.force = load.force.map(|value| value * share);
            load.moment = load.moment.map(|value| value * share);
        }
        assert!(compare(&joint) >= 5, "share {share}");
    }
}

#[test]
fn every_row_has_a_cell_for_every_column() {
    let table = checks(&Joint::example());
    let columns = table.columns.len();
    assert!(table.rows.iter().all(|row| row.len() == columns));
}
