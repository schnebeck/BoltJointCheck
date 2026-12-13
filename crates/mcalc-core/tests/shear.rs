// MCalc - crates/mcalc-core/tests/shear.rs
// Tests of shearing of the bolt and of the bearing pressure on the hole wall.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use mcalc_core::calc::single::shear::{Shear, SHEAR_SAFETY_REQUIRED};
use mcalc_core::calc::single::verify;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b2.mcalc");

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

/// Example B2 of VDI 2230 Blatt 1: twelve bolts M16 - 10.9 on two plates
/// of EN-GJL-250, 30 mm each, shank of 42 mm, 8.4 kN transverse load per bolt.
fn coupling() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn shear_of(joint: &Joint) -> Shear {
    let found = verify(joint).unwrap();
    found.checks.shear.expect("transverse load")
}

#[test]
fn b2_shear_stress_in_the_shank_matches_the_example() {
    let shear = shear_of(&coupling());
    // B2: tau_Qmax = 8400 N / 201.06 mm^2 = 41.8 MPa in the shank A_N.
    assert_within(shear.load, 8400.0, 1e-3);
    assert_within(shear.area, 201.06, 1e-4);
    assert_within(shear.stress, 41.8, 2e-3);
    // tau_B = 0.62 R_m,min with R_m,min = 1040 MPa of class 10.9.
    assert_within(shear.strength, 644.8, 1e-9);
    assert_within(shear.safety, 644.8 / (8400.0 / 201.06), 1e-3);
    assert!(shear.safety >= SHEAR_SAFETY_REQUIRED);
}

#[test]
fn b2_hole_bearing_follows_equation_222() {
    let bearing = shear_of(&coupling()).bearing.expect("clamped body");
    // h d R_p0,2 / F_Q = 30 * 16 * 165 / 8400 with the cast iron limit.
    assert_within(bearing.thickness, 30.0, 1e-12);
    assert_within(bearing.proof_stress, 165.0, 1e-12);
    assert_within(bearing.safety, 30.0 * 16.0 * 165.0 / 8400.0, 1e-3);
}

#[test]
fn thread_in_the_interface_shears_over_the_stress_area() {
    let mut joint = coupling();
    joint.fasteners[0].shank_length = 20.0;
    let shear = shear_of(&joint);
    // A_S of M16 is 156.67 mm^2.
    assert_within(shear.area, 156.67, 1e-3);
    assert_within(shear.stress, 8400.0 / 156.67, 1e-3);
}

#[test]
fn fitted_shank_fills_the_hole() {
    let plain = verify(&coupling()).unwrap();
    let mut joint = coupling();
    joint.fasteners[0].fitted = true;
    let fitted = verify(&joint).unwrap();
    let shear = fitted.checks.shear.clone().expect("transverse load");
    assert_within(shear.diameter, 17.0, 1e-12);
    assert_within(shear.area, PI / 4.0 * 17.0 * 17.0, 1e-12);
    let bearing = shear.bearing.expect("clamped body");
    assert_within(bearing.safety, 30.0 * 17.0 * 165.0 / 8400.0, 1e-3);
    // The thicker shank makes the bolt stiffer.
    assert!(fitted.resilience.bolt < plain.resilience.bolt);
}

#[test]
fn no_transverse_load_needs_no_shear_check() {
    let mut joint = coupling();
    for load in &mut joint.loads {
        load.moment = [0.0; 3];
        load.force = [0.0; 3];
    }
    joint.assembly.clamp_load = 1000.0;
    let found = verify(&joint).unwrap();
    assert!(found.checks.shear.is_none());
}
