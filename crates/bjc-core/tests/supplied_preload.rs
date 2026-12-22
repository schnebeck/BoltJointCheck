// BoltJointCheck - crates/bjc-core/tests/supplied_preload.rs
// Required assembly preloads from the clamp loads of a model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! F_Mmin = max(F_Q / mu_T, F_KP) + F_PA + F_Z, (R5/1) of VDI 2230
//! Blatt 1 with the values of the model, and F_Mmax = alpha_A F_Mmin,
//! (R6/1), by hand.

use bjc_core::calc::single::supplied::{ClampAt, Supplied};
use bjc_core::calc::single::{supplied_tables, verify_supplied};
use bjc_core::model::Joint;
use bjc_core::table::Cell;

fn close(found: f64, expected: f64) {
    let scale = expected.abs().max(1.0);
    assert!(
        (found - expected).abs() <= 1e-9 * scale,
        "{found} against {expected}"
    );
}

/// The example joint; the second bolt asks for the largest clamp load
/// against slipping, the third one has the largest relief of the plate
/// force.
fn case(friction: f64, relief: f64) -> (Joint, Supplied) {
    let mut joint = Joint::example();
    joint.assembly.load_ratio = 0.0;
    joint.assembly.clamp_load = 2000.0;
    let count = joint.bolts().len();
    let mut clamps = vec![
        ClampAt {
            residual: 9000.0,
            relief: 100.0,
            friction: 500.0,
            slip: 18.0,
        };
        count
    ];
    clamps[1].friction = friction;
    clamps[1].slip = 9000.0 / friction;
    clamps[2].relief = relief;
    let loads = Supplied {
        preload: 20_000.0,
        forces: vec![100.0; count],
        moments: vec![0.0; count],
        clamp: 60_000.0,
        stress_thread: None,
        lower: None,
        lower_thread: None,
        clamps: Some(clamps),
        opened: Some(0.0),
        shears: None,
    };
    (joint, loads)
}

#[test]
fn the_bolt_with_the_largest_minimum_preload_governs() {
    let (joint, loads) = case(12_000.0, 3000.0);
    let result = verify_supplied(&joint, 0, &loads).unwrap();
    let preload = &result.preload;
    let alpha = joint.fasteners[0].tightening_factor;
    let at_shear = 12_000.0_f64.max(2000.0) + 100.0;
    let at_relief = 500.0_f64.max(2000.0) + 3000.0;
    let governing = if at_shear > at_relief { 1 } else { 2 };
    let expected = at_shear.max(at_relief) + preload.embedding_loss;
    assert_eq!(preload.governing, governing);
    close(preload.required_min, expected);
    close(preload.required_max, alpha * expected);
    let required = result.taken.unwrap().required.unwrap();
    assert_eq!(required.bolt, governing);
}

#[test]
fn r7_compares_the_permitted_preload_with_f_mmax() {
    let (joint, loads) = case(12_000.0, 3000.0);
    let result = verify_supplied(&joint, 0, &loads).unwrap();
    let preload = &result.preload;
    let tables = supplied_tables(&joint, &[(0, loads.clone())]).unwrap();
    let is_r7 = |row: &&Vec<Cell>| row.first() == Some(&Cell::text("R7"));
    let rows: Vec<&Vec<Cell>> = tables
        .iter()
        .flat_map(|table| &table.rows)
        .filter(is_r7)
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0][2],
        Cell::Number(preload.permitted / preload.required_max)
    );
    let mut without = loads;
    without.clamps = None;
    let tables = supplied_tables(&joint, &[(0, without)]).unwrap();
    let rows = tables.iter().flat_map(|table| &table.rows);
    assert_eq!(rows.filter(is_r7).count(), 0);
}

#[test]
fn without_transverse_loads_local_shear_asks_no_clamp_load() {
    let (mut joint, loads) = case(12_000.0, 3000.0);
    joint.loads[0].force = [0.0, 8000.0, 0.0];
    let result = verify_supplied(&joint, 0, &loads).unwrap();
    let required = result.taken.unwrap().required.unwrap();
    assert_eq!(required.friction, 0.0);
    assert_eq!(required.bolt, 2);
    close(
        result.preload.required_min,
        2000.0 + 3000.0 + result.preload.embedding_loss,
    );
}
