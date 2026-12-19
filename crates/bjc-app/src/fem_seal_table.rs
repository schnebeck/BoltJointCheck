// BoltJointCheck - crates/bjc-app/src/fem_seal_table.rs
// Result table of the O-ring in a ring groove.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! One table per groove: the force of the ring under preload and under
//! load, and with a ring of the norm its squeeze as installed and under
//! load where the interface lifts off most, against the least squeeze of
//! the norm. The state row says whether the ring stays pressed and above
//! that least squeeze; it makes no claim on tightness.

use bjc_core::model::Joint;
use bjc_core::table::{Cell, Column, ResultTable};
use bjc_fem::result::SealResult;

const PERCENT: f64 = 100.0;

fn quantity(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

/// Key of the state of the ring under load.
fn state(squeeze: f64, least: f64) -> &'static str {
    if squeeze <= 0.0 {
        "fem.seal_free"
    } else if squeeze < least {
        "fem.seal_low"
    } else {
        "fem.seal_pressed"
    }
}

pub fn seal_table(joint: &Joint, seal: &SealResult) -> ResultTable {
    let name = joint
        .bodies
        .get(seal.body)
        .map_or("", |body| body.name.as_str());
    let mut rows = vec![vec![
        Cell::Label("fem.seal_body"),
        Cell::text(name),
        Cell::text(""),
    ]];
    if let Some([installed, _]) = seal.installed {
        rows.push(quantity("fem.seal_installed", PERCENT * installed, "%"));
    }
    rows.push(quantity("fem.seal_force_preload", seal.force[0], "N"));
    rows.push(quantity("fem.seal_force", seal.force[1], "N"));
    rows.push(quantity("fem.seal_line_preload", seal.line[0], "N/mm"));
    rows.push(quantity("fem.seal_line", seal.line[1], "N/mm"));
    if let (Some(squeeze), Some([_, least])) = (seal.squeeze[1], seal.installed) {
        rows.push(quantity("fem.seal_squeeze", PERCENT * squeeze, "%"));
        rows.push(quantity("fem.seal_squeeze_min", PERCENT * least, "%"));
        rows.push(vec![
            Cell::Label("fem.seal_state"),
            Cell::Label(state(squeeze, least)),
            Cell::text(""),
        ]);
    }
    let columns = vec![
        Column::text("col.quantity"),
        Column::number("col.value", "", 2),
        Column::text("col.unit"),
    ];
    ResultTable {
        title: "table.fem_seal",
        subject: String::new(),
        columns,
        rows,
    }
}
