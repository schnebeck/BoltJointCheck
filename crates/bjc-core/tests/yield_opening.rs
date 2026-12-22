// BoltJointCheck - crates/bjc-core/tests/yield_opening.rs
// Opening of the interface under a bolt tightened beyond the yield point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 1:2015-11, Eq. (87), (164) and (166): F_V1min with the
//! largest friction in the thread is the smallest preload in service.

use bjc_core::calc::single::lift_off::lift_off;
use bjc_core::calc::single::point::point;
use bjc_core::calc::single::supplied::{ClampAt, Supplied};
use bjc_core::calc::single::{verify, verify_supplied};
use bjc_core::calc::CalcKind;
use bjc_core::model::{Joint, Pattern};
use bjc_core::table::Cell;
use bjc_core::yielding::BeyondYield;

/// One bolt in the middle of the example plates under the axial load
/// `axial`, tightened beyond the yield point; no clamp load is asked for.
fn pulled(axial: f64) -> Joint {
    let mut joint = Joint::example();
    joint.patterns = vec![Pattern::single("A", 0.0, 0.0)];
    joint.loads.truncate(1);
    joint.loads[0].point = [0.0; 3];
    joint.loads[0].force = [0.0, axial, 0.0];
    joint.loads[0].moment = [0.0; 3];
    joint.assembly.clamp_load = 0.0;
    joint.fasteners[0].tightening_factor = 1.0;
    let friction = joint.fasteners[0].friction_thread;
    joint.fasteners[0].beyond_yield = Some(BeyondYield::for_friction(friction));
    joint
}

fn clamp_row(joint: &Joint) -> Vec<Cell> {
    let tables = CalcKind::SingleBolt.run(joint).expect("tables");
    let checks = tables.iter().find(|table| table.title == "table.checks");
    let rows = &checks.expect("table of the checks").rows;
    let named = |row: &&Vec<Cell>| row[1] == Cell::Label("sym.clamp_yield_min");
    rows.iter().find(named).expect("row of F_KR1min").clone()
}

/// Just above F_V1min the interface opens, although no clamp load is asked
/// for; just below it stays closed.
#[test]
fn an_opening_interface_fails_without_a_required_clamp_load() {
    let limit = verify(&pulled(1000.0))
        .unwrap()
        .checks
        .yielding
        .unwrap()
        .preload_min;
    // F_V1 falls with F_SA, so the limit is found by a few steps.
    let mut axial = limit;
    for _ in 0..60 {
        let found = verify(&pulled(axial)).unwrap();
        axial += found.preload.demands[0].clamp_residual / 2.0;
    }
    let row = clamp_row(&pulled(1.01 * axial));
    assert!(
        matches!(row[2], Cell::Number(value) if value < 0.0),
        "{row:?}"
    );
    assert_eq!(row[5], Cell::Label("verdict.failed"));
    assert_eq!(lift_off(&pulled(1.01 * axial)).len(), 1);
    let row = clamp_row(&pulled(0.99 * axial));
    assert_eq!(row[5], Cell::Label("verdict.fulfilled"));
    assert!(lift_off(&pulled(0.99 * axial)).is_empty());
}

/// The preload for the finite element model stays below F_M0,2min with
/// mu_Gmax.
#[test]
fn the_model_preload_counts_with_the_largest_friction() {
    let joint = pulled(1000.0);
    let rough = verify(&joint).unwrap().checks.yielding.unwrap().rough;
    let found = point(&joint, 0).unwrap();
    assert!(found.smallest <= rough.assembly);
    assert!(found.smallest < found.permitted);
}

/// The clamp load of a model drops by what F_V1min lies below the preload
/// of the model.
#[test]
fn the_clamp_load_of_a_model_follows_the_first_loading() {
    let joint = pulled(1000.0);
    let clamp = ClampAt {
        residual: 10_000.0,
        relief: 1000.0,
        friction: 0.0,
        slip: f64::INFINITY,
    };
    let preload = point(&joint, 0).unwrap().service;
    let supplied = Supplied {
        preload,
        forces: vec![20_000.0],
        moments: vec![0.0],
        clamp: 10_000.0,
        stress_thread: None,
        lower: None,
        lower_thread: None,
        clamps: Some(vec![clamp]),
        opened: Some(0.0),
        shears: None,
    };
    let found = verify_supplied(&joint, 0, &supplied).unwrap();
    let least = found.checks.yielding.unwrap().preload_min;
    assert!(least < preload);
    let (_, residual) = found.taken.unwrap().residual.unwrap();
    assert!((residual - (10_000.0 - (preload - least))).abs() < 1e-6);
}
