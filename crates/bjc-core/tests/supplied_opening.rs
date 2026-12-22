// BoltJointCheck - crates/bjc-core/tests/supplied_opening.rs
// Lifting off in the verification with the bolt loads of a model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::single::supplied::{ClampAt, Supplied, OPENED_LIMIT};
use bjc_core::calc::single::{supplied_tables, verify_all, verify_supplied};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_core::table::Cell;

const CYLINDER_COVER: &str = include_str!("../../../samples/vdi-2230-1-b5.bjc");
const RELIEF: f64 = 18_000.0;

fn joint() -> Joint {
    Project::from_text(CYLINDER_COVER).expect("sample").joint
}

fn loads(joint: &Joint, opened: f64) -> Supplied {
    let count = joint.bolts().len();
    let clamp = ClampAt {
        residual: 80_000.0,
        relief: RELIEF,
        friction: 0.0,
        slip: f64::INFINITY,
    };
    Supplied {
        preload: 100_000.0,
        forces: vec![500.0; count],
        moments: vec![0.0; count],
        clamp: 1.0e6,
        stress_thread: None,
        lower: None,
        lower_thread: None,
        clamps: Some(vec![clamp; count]),
        opened: Some(opened),
        shears: None,
    }
}

/// The verdict of the check of the opened share.
fn verdict(opened: f64) -> Cell {
    let joint = joint();
    let tables = supplied_tables(&joint, &[(0, loads(&joint, opened))]).expect("tables");
    let mut rows = tables.iter().flat_map(|table| &table.rows);
    let found = rows.find(|row| row.contains(&Cell::Label("sym.opened_share")));
    found.expect("a check of the opening")[5].clone()
}

#[test]
fn the_load_may_open_no_more_than_the_mesh_can_tell() {
    assert_eq!(verdict(0.0), Cell::Label("verdict.fulfilled"));
    assert_eq!(verdict(OPENED_LIMIT), Cell::Label("verdict.fulfilled"));
    let beyond = 1.1 * OPENED_LIMIT;
    assert_eq!(verdict(beyond), Cell::Label("verdict.partly_open"));
}

#[test]
fn the_clamp_load_against_opening_enters_the_required_preload() {
    let joint = joint();
    let model = &verify_all(&joint).expect("model calculation")[0].preload;
    let expected = model.demands[0].clamp_opening;
    assert!(expected > 0.0);
    let found = verify_supplied(&joint, 0, &loads(&joint, 0.0)).expect("verification");
    let required = found.taken.and_then(|taken| taken.required).expect("R5");
    let opening = required.opening.expect("F_KA");
    assert!((opening - expected).abs() < 1e-6 * expected);
    let least = expected + RELIEF + found.preload.embedding_loss;
    assert!((found.preload.required_min - least).abs() < 1e-6 * least);
}
