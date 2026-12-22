// BoltJointCheck - crates/bjc-core/tests/fittings.rs
// Tests of nut and washers in the single-bolt verification.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use bjc_core::assembly::{JointKind, StrengthClass};
use bjc_core::calc::single::bearing::Face;
use bjc_core::calc::single::verify;
use bjc_core::calc::CalcError;
use bjc_core::data::embedding::{guide, Loading, Roughness};
use bjc_core::data::parts;
use bjc_core::fittings::{NutClass, Turned, Washer};
use bjc_core::model::Joint;

const WASHER_LIMIT: f64 = 900.0;

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

fn ring(outer: f64, inner: f64) -> f64 {
    PI / 4.0 * (outer * outer - inner * inner)
}

fn with_washers() -> Joint {
    let mut joint = Joint::example();
    let washer = Washer::for_size(12.0, WASHER_LIMIT);
    joint.fasteners[0].washer_head = Some(washer);
    joint.fasteners[0].washer_nut = Some(washer);
    joint
}

#[test]
fn tables_hold_the_sizes_of_the_standards() {
    // DIN EN ISO 4032, Table 1 and DIN EN ISO 7089, Table 1.
    assert_eq!(parts::nut(12.0), Some([16.63, 10.8]));
    assert_eq!(parts::nut(30.0), Some([42.75, 25.6]));
    assert_eq!(parts::washer(12.0), Some([13.0, 24.0, 2.5]));
    assert_eq!(parts::washer(39.0), Some([42.0, 72.0, 6.0]));
    assert_eq!(parts::nut(13.0), None);
    let washer = Washer::for_size(13.0, WASHER_LIMIT);
    assert_within(washer.outer, 26.0, 1e-12);
}

#[test]
fn washers_lengthen_the_clamp_length() {
    let plain = verify(&Joint::example()).unwrap().resilience;
    let washered = verify(&with_washers()).unwrap().resilience;
    assert_within(washered.clamp_length, plain.clamp_length + 5.0, 1e-12);
    assert!(washered.bolt > plain.bolt);
}

#[test]
fn every_bearing_surface_is_checked() {
    let joint = with_washers();
    let checks = verify(&joint).unwrap().checks;
    let faces: Vec<Face> = checks.bearings.iter().map(|bearing| bearing.face).collect();
    let expected = [
        Face::HeadOnWasher,
        Face::HeadWasherOnPart,
        Face::NutOnWasher,
        Face::NutWasherOnPart,
    ];
    assert_eq!(faces, expected);
    // Head on washer: between d_W = 16.6 and the hole of the washer, 13 mm.
    assert_within(checks.bearings[0].area, ring(16.6, 13.0), 1e-12);
    assert_within(checks.bearings[0].limit, WASHER_LIMIT, 1e-12);
    // Washer on part: d_Wa = 16.6 + 1.6 * 2.5 = 20.6 mm, Eq. (194), down to
    // the clearance hole of 13.5 mm.
    assert_within(checks.bearings[1].area, ring(20.6, 13.5), 1e-12);
    assert_within(
        checks.bearings[1].limit,
        joint.bodies[1].material.limit_pressure,
        1e-12,
    );
    let smallest = checks
        .bearings
        .iter()
        .map(|bearing| bearing.safety)
        .fold(f64::MAX, f64::min);
    assert_within(checks.pressure_safety, smallest, 1e-12);
}

#[test]
fn thin_wide_washer_spreads_no_further_than_its_rim() {
    let mut joint = with_washers();
    let washer = Washer {
        inner: 13.0,
        outer: 18.0,
        thickness: 3.0,
        limit_pressure: WASHER_LIMIT,
        modulus: 205_000.0,
        limit_pressure_hot: None,
    };
    joint.fasteners[0].washer_head = Some(washer);
    let checks = verify(&joint).unwrap().checks;
    assert_within(checks.bearings[1].area, ring(18.0, 13.5), 1e-12);
}

#[test]
fn tapped_joint_has_neither_nut_nor_nut_washer() {
    let mut joint = with_washers();
    joint.assembly.joint_kind = JointKind::Tapped;
    joint.fasteners[0].shank_length = 5.0;
    let result = verify(&joint).unwrap();
    assert_eq!(result.checks.bearings.len(), 2);
    assert_eq!(result.checks.nut_carries, None);
    // One body of 15 mm and the washer under the head.
    assert_within(result.resilience.clamp_length, 17.5, 1e-12);
}

#[test]
fn nut_class_has_to_reach_the_class_of_the_bolt() {
    let mut joint = Joint::example();
    assert_eq!(verify(&joint).unwrap().checks.nut_carries, Some(true));
    joint.fasteners[0].strength = StrengthClass::Class109;
    assert_eq!(verify(&joint).unwrap().checks.nut_carries, Some(false));
    joint.fasteners[0].nut.class = NutClass::Class12;
    assert_eq!(verify(&joint).unwrap().checks.nut_carries, Some(true));
}

#[test]
fn torque_uses_the_bearing_surface_of_the_turned_part() {
    let head_turned = verify(&Joint::example()).unwrap().preload;
    let mut joint = Joint::example();
    joint.fasteners[0].turned = Turned::Nut;
    joint.fasteners[0].nut.bearing_diameter = 20.0;
    let nut_turned = verify(&joint).unwrap().preload;
    assert_within(nut_turned.permitted, head_turned.permitted, 1e-12);
    // D_Km grows from (16.6 + 13.5) / 2 to (20 + 13.5) / 2.
    let friction = joint.fasteners[0].friction_head;
    let gain = head_turned.permitted * friction * (33.5 - 30.1) / 4.0;
    assert_within(nut_turned.torque - head_turned.torque, gain, 1e-9);
}

#[test]
fn unusable_washer_is_named() {
    let mut joint = with_washers();
    joint.fasteners[0].washer_head.as_mut().unwrap().thickness = 0.0;
    assert_eq!(verify(&joint).unwrap_err(), CalcError::AssemblyValue);
    let mut joint = with_washers();
    joint.fasteners[0].washer_head.as_mut().unwrap().inner = 17.0;
    assert_eq!(verify(&joint).unwrap_err(), CalcError::BearingArea);
}

/// VDI 2230 Blatt 1:2015-11, Table 5, Rz from 10 to below 40 micrometres.
#[test]
fn embedding_guide_counts_the_surfaces() {
    // Thread 3, head and nut 3 each, one inner interface 2 micrometres.
    let plain = guide_of(&Joint::example(), Roughness::Medium, Loading::Axial);
    assert_within(plain, 0.011, 1e-12);
    // Two washers add two inner interfaces.
    let washered = guide_of(&with_washers(), Roughness::Medium, Loading::Axial);
    assert_within(washered, 0.015, 1e-12);
    // Shear: thread 3, head and nut 4.5 each, interface 2.5 micrometres.
    let sheared = guide_of(&Joint::example(), Roughness::Medium, Loading::Shear);
    assert_within(sheared, 0.0145, 1e-12);
    let mut tapped = Joint::example();
    tapped.assembly.joint_kind = JointKind::Tapped;
    let single = guide_of(&tapped, Roughness::Fine, Loading::Axial);
    assert_within(single, 0.007, 1e-12);
}

/// Guide value of the embedding at a bolting point of the first fastener type.
fn guide_of(joint: &Joint, roughness: Roughness, loading: Loading) -> f64 {
    guide(joint, &joint.fasteners[0], roughness, loading)
}
