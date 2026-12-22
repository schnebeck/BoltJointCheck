// BoltJointCheck - crates/bjc-core/tests/supplied.rs
// Single-bolt verification with bolt loads that a model delivers directly.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Expected values follow VDI 2230 Blatt 2:2014-12, Eq. (90), (93), (94),
//! and Blatt 1, (R8/1), by hand from the thread data of the joint.

use std::f64::consts::PI;

use bjc_core::calc::single::supplied::{Slip, Supplied};
use bjc_core::calc::single::{supplied_tables, verify, verify_supplied};
use bjc_core::data::thread;
use bjc_core::model::{Joint, Load};
use bjc_core::table::{Cell, ResultTable};

const PRELOAD: f64 = 20_000.0;
const CLAMP: f64 = 60_000.0;

/// The example joint without alternating share of the load.
fn joint() -> Joint {
    let mut joint = Joint::example();
    joint.assembly.load_ratio = 0.0;
    joint
}

/// Loads for the bolts of the only fastener type: the second bolt carries
/// the largest force, the third one the largest stress through its moment.
fn loads(joint: &Joint) -> Supplied {
    let count = joint.bolts().len();
    let mut forces = vec![100.0; count];
    let mut moments = vec![0.0; count];
    forces[1] = 900.0;
    forces[2] = 600.0;
    moments[2] = -4000.0;
    Supplied {
        preload: PRELOAD,
        forces,
        moments,
        clamp: CLAMP,
        stress_thread: None,
        lower: None,
        lower_thread: None,
        clamps: None,
        opened: Some(0.0),
        shears: None,
    }
}

fn sections(joint: &Joint) -> (f64, f64) {
    let fastener = &joint.fasteners[0];
    let thread = thread::lookup(fastener.diameter, fastener.pitch).unwrap();
    let modulus = PI / 32.0 * thread.stress_diameter().powi(3);
    (thread.stress_area(), modulus)
}

fn close(found: f64, expected: f64) {
    let scale = expected.abs().max(1.0);
    assert!(
        (found - expected).abs() <= 1e-9 * scale,
        "{found} against {expected}"
    );
}

fn has_label(table: &ResultTable, key: &str) -> bool {
    let is_key = |cell: &Cell| matches!(cell, Cell::Label(label) if *label == key);
    table.rows.iter().any(|row| row.iter().any(is_key))
}

#[test]
fn the_bolt_with_the_largest_nominal_stress_is_verified() {
    let joint = joint();
    let (area, modulus) = sections(&joint);
    let result = verify_supplied(&joint, 0, &loads(&joint)).unwrap();
    let taken = result.taken.unwrap();
    assert!(900.0 / area < 600.0 / area + 4000.0 / modulus);
    assert_eq!(taken.bolt, 2);
    assert_eq!(result.preload.governing, 2);
    close(taken.stress, 600.0 / area + 4000.0 / modulus);
    close(taken.moment, 4000.0);
}

#[test]
fn bolt_load_and_alternating_stress_follow_the_supplied_loads() {
    let joint = joint();
    let (area, modulus) = sections(&joint);
    let result = verify_supplied(&joint, 0, &loads(&joint)).unwrap();
    let permitted = verify(&joint).unwrap().preload.permitted;
    // The largest force belongs to another bolt than the largest stress.
    close(result.checks.additional_load, 900.0);
    close(result.checks.bolt_load, permitted + 900.0);
    close(
        result.checks.amplitude,
        (600.0 / area + 4000.0 / modulus) / 2.0,
    );
    let expected = result.checks.fatigue_limit.unwrap() / result.checks.amplitude;
    close(result.checks.fatigue_safety.unwrap(), expected);
    close(result.preload.required_max, permitted);
}

#[test]
fn the_working_stress_of_r8_adds_the_bending_of_m_sa() {
    // Eq. (149): sigma_red,B = sqrt((F_Smax / A_S + M_SA / W_S)^2 + 3 (k tau)^2).
    // The torsion term is the same with and without the moment.
    let joint = joint();
    let (area, modulus) = sections(&joint);
    let mut loads = loads(&joint);
    loads.forces[1] = 0.0;
    let bent = verify_supplied(&joint, 0, &loads).unwrap().checks;
    loads.moments[2] = 0.0;
    let straight = verify_supplied(&joint, 0, &loads).unwrap().checks;
    close(straight.bolt_load, bent.bolt_load);
    let tension = bent.bolt_load / area;
    let found = bent.working_stress.powi(2) - straight.working_stress.powi(2);
    let expected = (tension + 4000.0 / modulus).powi(2) - tension.powi(2);
    close(found, expected);
}

#[test]
fn a_load_ratio_without_the_lower_state_leaves_the_alternating_stress_out() {
    let mut joint = joint();
    joint.assembly.load_ratio = 0.5;
    let result = verify_supplied(&joint, 0, &loads(&joint)).unwrap();
    assert!(!result.taken.unwrap().fatigue);
    assert_eq!(result.checks.fatigue_safety, None);
    let tables = supplied_tables(&joint, &[(0, loads(&joint))]).unwrap();
    assert!(has_label(&tables[0], "verdict.second_case"));
}

#[test]
fn slipping_is_judged_by_the_residual_clamp_load() {
    let mut joint = joint();
    let load = |force: [f64; 3], moment: [f64; 3]| Load {
        name: "L".to_string(),
        point: [0.0, 0.0, 0.0],
        force,
        moment,
        plate_pressure: false,
    };
    joint.loads = vec![load([3000.0, 500.0, 4000.0], [0.0; 3])];
    let friction = joint.assembly.friction_interface;
    let taken = verify_supplied(&joint, 0, &loads(&joint))
        .unwrap()
        .taken
        .unwrap();
    let Slip::Safety(safety) = taken.slip else {
        panic!("no safety: {:?}", taken.slip);
    };
    close(safety, friction * CLAMP / 5000.0);

    joint.loads = vec![load([0.0, 500.0, 0.0], [0.0; 3])];
    let taken = verify_supplied(&joint, 0, &loads(&joint))
        .unwrap()
        .taken
        .unwrap();
    assert_eq!(taken.slip, Slip::NoLoad);

    joint.loads = vec![load([3000.0, 0.0, 0.0], [0.0, 9000.0, 0.0])];
    let taken = verify_supplied(&joint, 0, &loads(&joint))
        .unwrap()
        .taken
        .unwrap();
    assert_eq!(taken.slip, Slip::Open);
}

#[test]
fn tables_name_the_loads_of_the_model_and_drop_the_preload_comparison() {
    let joint = joint();
    let tables = supplied_tables(&joint, &[(0, loads(&joint))]).unwrap();
    assert_eq!(tables[0].title, "table.checks");
    assert!(!has_label(&tables[0], "sym.preload_ratio"));
    assert!(has_label(&tables[0], "sym.slip_global"));
    let taken = tables.iter().find(|table| table.title == "table.supplied");
    assert!(taken.is_some_and(|table| has_label(table, "sym.added_moment")));
    // The bending stress of M_SA that R8 and R9 take is a line of its own.
    assert!(taken.is_some_and(|table| has_label(table, "sym.added_bending")));
}

#[test]
fn loads_of_the_model_calculation_carry_no_supplied_part() {
    let result = verify(&joint()).unwrap();
    assert_eq!(result.taken, None);
}
