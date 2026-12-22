// BoltJointCheck - crates/bjc-core/tests/supplied_limits.rs
// Loads of a model whose interface opens, slips or has another preload.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::single::point::point;
use bjc_core::calc::single::supplied::{ClampAt, Supplied};
use bjc_core::calc::single::{supplied_tables, verify, verify_supplied};
use bjc_core::model::Joint;
use bjc_core::table::Cell;

const RESIDUAL: f64 = 12_000.0;

fn clamp(residual: f64, slip: f64) -> ClampAt {
    ClampAt {
        residual,
        relief: 1000.0,
        friction: if slip > 0.0 {
            residual / slip
        } else {
            f64::INFINITY
        },
        slip,
    }
}

/// Loads of a model that leaves the clamp loads `clamps` at the bolts.
fn loads(joint: &Joint, clamps: Vec<ClampAt>) -> Supplied {
    let count = joint.bolts().len();
    assert_eq!(clamps.len(), count);
    Supplied {
        preload: point(joint, 0).expect("point").service,
        forces: vec![1000.0; count],
        moments: vec![2000.0; count],
        clamp: clamps.iter().map(|clamp| clamp.residual).sum(),
        stress_thread: None,
        lower: None,
        lower_thread: None,
        clamps: Some(clamps),
        opened: Some(0.0),
        shears: None,
    }
}

fn checks(joint: &Joint, supplied: &Supplied) -> Vec<Vec<Cell>> {
    let tables = supplied_tables(joint, &[(0, supplied.clone())]).expect("tables");
    let table = tables
        .into_iter()
        .find(|table| table.title == "table.checks");
    table.expect("checks").rows
}

fn row(rows: &[Vec<Cell>], key: &'static str) -> Option<Vec<Cell>> {
    rows.iter().find(|row| row[1] == Cell::Label(key)).cloned()
}

/// The example joint without a required clamp load.
fn joint() -> Joint {
    let mut joint = Joint::example();
    joint.assembly.clamp_load = 0.0;
    joint.assembly.load_ratio = 0.0;
    joint
}

/// Contact holds no tension: an open interface has the clamp load zero, not
/// a negative one.
#[test]
fn an_interface_that_opens_at_a_bolt_fails() {
    let joint = joint();
    let count = joint.bolts().len();
    let mut clamps = vec![clamp(RESIDUAL, 2.0); count];
    let held = checks(&joint, &loads(&joint, clamps.clone()));
    assert!(row(&held, "sym.clamp_residual_min").is_none());
    clamps[1].residual = 0.0;
    let open = checks(&joint, &loads(&joint, clamps));
    let found = row(&open, "sym.clamp_residual_min").expect("row of R2");
    assert_eq!(found[5], Cell::Label("verdict.failed"));
    assert_eq!(found[6], Cell::text(&joint.bolts()[1].name));
}

/// Without friction left at a bolt S_G is zero, and no F_Mmin follows.
#[test]
fn an_interface_without_friction_fails_against_slipping() {
    let joint = joint();
    let mut clamps = vec![clamp(RESIDUAL, 2.0); joint.bolts().len()];
    clamps[2] = clamp(0.0, 0.0);
    let supplied = loads(&joint, clamps);
    let rows = checks(&joint, &supplied);
    let found = row(&rows, "sym.slip_safety").expect("row of R12");
    assert_eq!(found[2], Cell::Number(0.0));
    assert_eq!(found[5], Cell::Label("verdict.failed"));
    assert!(row(&rows, "sym.preload_ratio").is_none());
    let taken = verify_supplied(&joint, 0, &supplied)
        .unwrap()
        .taken
        .unwrap();
    assert!(taken.required.is_none());
}

/// A preload given above F_Vmin holds more clamp load than the joint keeps
/// in service: F_KR falls by the difference and S_G with it.
#[test]
fn a_preload_above_the_smallest_one_lends_no_clamp_load() {
    let joint = joint();
    let count = joint.bolts().len();
    let mut supplied = loads(&joint, vec![clamp(RESIDUAL, 2.0); count]);
    supplied.preload += 3000.0;
    let taken = verify_supplied(&joint, 0, &supplied)
        .unwrap()
        .taken
        .unwrap();
    let (_, residual) = taken.residual.unwrap();
    assert!((residual - (RESIDUAL - 3000.0)).abs() < 1e-6, "{residual}");
    let (_, slip) = taken.slip_model.unwrap();
    assert!((slip - 2.0 * (RESIDUAL - 3000.0) / RESIDUAL).abs() < 1e-9);
    // One below it is on the safe side and counts as it is.
    supplied.preload -= 5000.0;
    let taken = verify_supplied(&joint, 0, &supplied)
        .unwrap()
        .taken
        .unwrap();
    assert!((taken.residual.unwrap().1 - RESIDUAL).abs() < 1e-6);
}

/// Bolts of two diameters: the rigid body mechanics gives no transverse
/// forces, the model does.
#[test]
fn the_shear_of_the_model_serves_where_the_rigid_one_is_missing() {
    let mut joint = joint();
    let mut other = joint.fasteners[0].clone();
    other.diameter = 10.0;
    other.pitch = 1.5;
    joint.fasteners.push(other);
    joint.patterns[0].fastener = 1;
    let count = joint
        .bolts()
        .iter()
        .filter(|bolt| bolt.fastener == 1)
        .count();
    assert!(count > 0);
    let mut supplied = loads(&joint, vec![clamp(RESIDUAL, 2.0); joint.bolts().len()]);
    for values in [&mut supplied.forces, &mut supplied.moments] {
        values.truncate(count);
    }
    supplied.clamps.as_mut().unwrap().truncate(count);
    let without = verify_supplied(&joint, 1, &supplied).unwrap();
    assert!(without.checks.shear.is_none());
    let mut shears = vec![500.0; count];
    shears[count - 1] = 900.0;
    supplied.shears = Some(shears);
    let found = verify_supplied(&joint, 1, &supplied).unwrap().checks.shear;
    let shear = found.expect("shearing");
    assert_eq!(shear.bolt, count - 1);
    assert_eq!(shear.load, 900.0);
}

/// The model starts from the preload that the operating temperatures leave,
/// Eq. (117) at F_Mzul / alpha_A - F_Z.
#[test]
fn a_thermal_loss_lowers_the_preload_of_the_model() {
    let cold = joint();
    let mut hot = cold.clone();
    hot.fasteners[0].temperature = 90.0;
    let [before, after] = [&cold, &hot].map(|joint| point(joint, 0).expect("point").service);
    let loss = verify(&hot).unwrap().preload.thermal.at(before);
    assert!(loss > 1000.0);
    assert!((before - after - loss).abs() < 1e-6 * before);
    // Hotter parts tighten the bolt; the smallest preload stays.
    let mut tight = cold.clone();
    for body in &mut tight.bodies {
        body.temperature = 90.0;
    }
    tight.fasteners[0].temperature = 20.0;
    let gain = point(&tight, 0).expect("point").service;
    assert!(gain >= before);
}
