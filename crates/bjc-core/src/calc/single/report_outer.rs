// BoltJointCheck - crates/bjc-core/src/calc/single/report_outer.rs
// Result table of the outside diameter D_A of every bolt.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Verification;
use crate::pattern::Bolt;
use crate::table::{Cell, Column, ResultTable};

/// D_A and Phi_K of every bolt; none for a type with a given D_A.
pub(super) fn table(result: &Verification, bolts: &[Bolt]) -> Option<ResultTable> {
    if result.outer.is_empty() {
        return None;
    }
    let row = |(bolt, outer): (&Bolt, &super::bolt_outer::BoltOuter)| {
        vec![
            Cell::text(&bolt.name),
            Cell::Number(outer.diameter),
            Cell::Number(outer.load_factor),
        ]
    };
    Some(ResultTable {
        title: "table.bolt_outer",
        subject: String::new(),
        columns: vec![
            Column::text("col.bolt"),
            Column::number("col.outer_diameter", "mm", 1),
            Column::number("col.load_factor", "", 3),
        ],
        rows: bolts.iter().zip(&result.outer).map(row).collect(),
    })
}
