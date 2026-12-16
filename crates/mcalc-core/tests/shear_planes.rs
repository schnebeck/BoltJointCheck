// MCalc - crates/mcalc-core/tests/shear_planes.rs
// Shear planes, rows of bolts, interaction and hole bearing of VDI 2230 Blatt 1, 5.5.6.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::single::shear::{Shear, SHEAR_SAFETY_REQUIRED};
use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::data::strength;
use mcalc_core::data::thread;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::shearing::BoltRow;

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b2.mcalc");
/// Shank cross-section of the M16 bolt of example B2 in mm^2.
const SHANK_AREA: f64 = 201.06;

fn near(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

/// Example B2 of VDI 2230 Blatt 1: twelve bolts M16 - 10.9 through two
/// plates of 30 mm, 8.4 kN transverse load per bolt.
fn coupling() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn shear_of(joint: &Joint) -> Shear {
    verify(joint)
        .unwrap()
        .checks
        .shear
        .expect("transverse load")
}

/// The plate under the head split in two gives a second interface in
/// the shank.
fn three_plates() -> Joint {
    let mut joint = coupling();
    let top = joint.bodies.len() - 1;
    joint.bodies[top].thickness = 15.0;
    let mut half = joint.bodies[top].clone();
    half.name = String::from("middle");
    joint.bodies.insert(top, half);
    joint
}

/// The load capacity is the sum over the q_F interfaces that transmit
/// the load (5.5.6.1); one interface counts once.
#[test]
fn every_transmitting_interface_adds_its_cross_section() {
    let single = shear_of(&three_plates());
    assert_eq!(single.planes, 1);
    near(single.area, SHANK_AREA, 1e-4);
    let mut joint = three_plates();
    joint.assembly.interfaces = 2.0;
    let double = shear_of(&joint);
    assert_eq!(double.planes, 2);
    near(double.area, 2.0 * SHANK_AREA, 1e-4);
    near(double.safety, 2.0 * single.safety, 1e-9);
    let mut joint = coupling();
    joint.assembly.interfaces = 2.0;
    assert_eq!(shear_of(&joint).planes, 1);
}

/// beta_1 = 1.075 - 0.005 n_S e_1 / d within 0.75 and 1, Eq. (214).
#[test]
fn a_row_in_coarse_holes_reduces_the_shearing_load() {
    let plain = shear_of(&coupling());
    let mut joint = coupling();
    joint.fasteners[0].shearing.row = Some(BoltRow {
        count: 6.0,
        pitch: 54.0,
    });
    let reduced = shear_of(&joint);
    let beta = 1.075 - 0.005 * 6.0 * 54.0 / 16.0;
    near(reduced.reduction, beta, 1e-12);
    near(reduced.safety, beta * plain.safety, 1e-12);
    let long = BoltRow {
        count: 40.0,
        pitch: 80.0,
    };
    assert_eq!(long.reduction(16.0), 0.75);
}

/// Eq. (223): 2.5 times Eq. (222) with the distances kept, half of it
/// with a short edge.
#[test]
fn kept_distances_raise_the_hole_bearing() {
    let plain = shear_of(&coupling()).bearing.unwrap();
    assert_eq!(plain.factor, 1.0);
    let mut joint = coupling();
    joint.fasteners[0].shearing.distances_kept = true;
    let kept = shear_of(&joint).bearing.unwrap();
    near(kept.safety, 2.5 * plain.safety, 1e-12);
    joint.fasteners[0].shearing.short_edge = true;
    let short = shear_of(&joint).bearing.unwrap();
    near(short.safety, 1.25 * plain.safety, 1e-12);
}

/// Eq. (221) once both ratios reach 0.25, with F_Szul = R_p0,2min A_0
/// and F_QzulS = A_tau tau_B / 1.1.
#[test]
fn axial_and_transverse_load_interact() {
    assert!(shear_of(&coupling()).interaction.is_none());
    let mut joint = coupling();
    for load in &mut joint.loads {
        load.force[0] *= 6.0;
        load.force[2] *= 6.0;
        load.moment[1] *= 6.0;
    }
    let found: Verification = verify(&joint).unwrap();
    let shear = found.checks.shear.unwrap();
    let fastener = &joint.fasteners[0];
    let thread = thread::lookup(fastener.diameter, fastener.pitch).unwrap();
    let proof = strength::proof_stress(fastener.strength, fastener.diameter);
    let yield_load = proof * fastener.smallest_section(&thread).area();
    let axial = found.checks.bolt_load / yield_load;
    let transverse = shear.load / (shear.area * shear.strength / SHEAR_SAFETY_REQUIRED);
    assert!(transverse >= 0.25);
    let expected = axial * axial + transverse * transverse;
    near(shear.interaction.unwrap(), expected, 1e-12);
}
