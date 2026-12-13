// MCalc - crates/mcalc-core/tests/engagement.rs
// Tests of the thread tolerances and of the length of thread engagement.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::assembly::JointKind;
use mcalc_core::calc::single::verify;
use mcalc_core::calc::CalcError;
use mcalc_core::data::thread;
use mcalc_core::data::tolerance::{internal_minor, limits};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;

const PISTON: &str = include_str!("../../../samples/vdi-2230-1-b1.mcalc");

fn assert_within(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

fn piston() -> Joint {
    Project::from_text(PISTON).expect("sample").joint
}

#[test]
fn limits_of_m12_follow_the_tolerance_tables() {
    let thread = thread::coarse(12.0).unwrap();
    assert_within(internal_minor(&thread), 10.106, 1e-3);
    let limits = limits(&thread).unwrap();
    // es = -34, T_d = 265, T_d2 = 150, T_D2 = 200, T_D1 = 335 micrometres.
    assert_within(limits.major_min, 11.701, 1e-9);
    assert_within(limits.pitch_min, 10.863 - 0.184, 1e-9);
    assert_within(limits.internal_pitch_max, 11.063, 1e-9);
    assert_within(
        limits.internal_minor_max,
        internal_minor(&thread) + 0.335,
        1e-9,
    );
}

#[test]
fn limits_depend_on_diameter_range_and_pitch() {
    let fine = thread::lookup(12.0, 1.25).unwrap();
    let limits_fine = limits(&fine).unwrap();
    assert_within(limits_fine.major_min, 12.0 - 0.028 - 0.212, 1e-9);
    assert_within(limits_fine.internal_pitch_max, fine.d2 + 0.180, 1e-9);
    let small = thread::coarse(10.0).unwrap();
    let limits_small = limits(&small).unwrap();
    // M10 x 1.5 lies in the range over 5.6 up to 11.2 mm.
    assert_within(limits_small.internal_pitch_max, small.d2 + 0.180, 1e-9);
    assert_within(limits_small.pitch_min, small.d2 - 0.032 - 0.132, 1e-9);
    let large = thread::coarse(64.0).unwrap();
    assert_within(
        limits(&large).unwrap().major_min,
        64.0 - 0.080 - 0.600,
        1e-9,
    );
}

#[test]
fn every_thread_from_m1_6_has_limits() {
    for d in thread::sizes() {
        for pitch in thread::pitches(d) {
            let thread = thread::lookup(d, pitch).unwrap();
            let found = limits(&thread);
            assert_eq!(found.is_some(), d >= 1.4, "M{d} x {pitch}");
        }
    }
}

/// Example B1: R_S = 0.93, the diagram gives m_eff / d = 0.8, the bolt
/// M12 x 60 offers 60 - 42 - 2 P = 14.5 mm.
#[test]
fn b1_length_of_engagement_matches_r11() {
    let found = verify(&piston()).unwrap().checks.engagement.unwrap();
    assert_within(found.strength_ratio, 0.93, 5e-3);
    assert!(found.internal_critical());
    assert_within(found.material_ratio, 25.0 / 12.0, 1e-12);
    assert_eq!(found.widening, Some(1.0));
    assert_within(found.required.unwrap(), 9.6, 0.2);
    assert_within(found.available, 14.5, 1e-9);
    assert!(found.fulfilled());
}

#[test]
fn nut_takes_the_place_of_the_length_of_engagement() {
    let checks = verify(&Joint::example()).unwrap().checks;
    assert_eq!(Joint::example().assembly.joint_kind, JointKind::Through);
    assert!(checks.engagement.is_none());
    assert!(checks.nut_carries.is_some());
    let row = verify(&Joint::example_row()).unwrap().checks;
    assert!(row.nut_carries.is_none());
    assert!(row.engagement.unwrap().fulfilled());
}

#[test]
fn weak_material_needs_a_longer_engagement() {
    let plain = verify(&piston()).unwrap().checks.engagement.unwrap();
    let mut joint = piston();
    joint.bodies[0].material.tensile_strength = 300.0;
    joint.bodies[0].material.shear_strength = 200.0;
    let weak = verify(&joint).unwrap().checks.engagement.unwrap();
    assert!(weak.strength_ratio < plain.strength_ratio);
    // The shear strength falls to 200 / 460; C_3 rises with the lower R_S.
    assert!(weak.required.unwrap() > 1.8 * plain.required.unwrap());
    assert!(!weak.fulfilled());
}

#[test]
fn strong_material_makes_the_bolt_thread_critical() {
    let mut joint = piston();
    joint.bodies[0].material.tensile_strength = 1200.0;
    joint.bodies[0].material.shear_strength = 900.0;
    let found = verify(&joint).unwrap().checks.engagement.unwrap();
    assert!(found.strength_ratio > 1.0);
    assert!(!found.internal_critical());
    // C_2 of Eq. (211) lies between 0.897 and 1.187.
    assert!(
        found.bending > 0.89 && found.bending < 1.19,
        "{}",
        found.bending
    );
    let required = found.required.unwrap();
    assert!(required > 0.4 * 12.0 && required < 1.2 * 12.0, "{required}");
}

#[test]
fn narrow_material_lowers_the_shear_area() {
    let mut joint = piston();
    joint.bodies[0].size_a = 20.0;
    let narrow = verify(&joint).unwrap().checks.engagement.unwrap();
    let ratio: f64 = 20.0 / 12.0;
    assert_within(
        narrow.widening.unwrap(),
        3.8 * ratio - ratio * ratio - 2.61,
        1e-12,
    );
    joint.bodies[0].size_a = 15.0;
    let outside = verify(&joint).unwrap().checks.engagement.unwrap();
    assert_eq!(outside.widening, None);
    assert_eq!(outside.required, None);
    assert!(!outside.fulfilled());
}

#[test]
fn engaged_length_ends_with_the_bolt_and_with_the_body() {
    let mut joint = piston();
    joint.fasteners[0].bolt_length = 42.0;
    assert_eq!(verify(&joint).unwrap_err(), CalcError::BoltLength);
    joint.fasteners[0].bolt_length = 100.0;
    let found = verify(&joint).unwrap().checks.engagement.unwrap();
    // The rod is 40 mm thick.
    assert_within(found.available, 40.0 - 3.5, 1e-9);
}
