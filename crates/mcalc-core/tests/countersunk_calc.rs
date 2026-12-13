// MCalc - crates/mcalc-core/tests/countersunk_calc.rs
// Tests of the single-bolt verification of a countersunk head.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The joint is the sample `countersunk-cover`: four screws ISO 10642 -
//! M10 x 30 - 10.9 in countersinks DIN 74 - F10 of a cover 15 mm thick on
//! a tapped base plate.

use std::f64::consts::PI;
use std::path::PathBuf;

use mcalc_core::assembly::{Counterbore, HeadKind};
use mcalc_core::calc::single::bearing::Face;
use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::data::thread;
use mcalc_core::fittings::Washer;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{validate, IssueKind};

fn sample() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("countersunk-cover.mcalc")).expect("sample");
    project.joint
}

/// The same joint with hexagon head bolts ISO 4017 on the cover and the
/// same length of engaged thread.
fn hexagon() -> Joint {
    let mut joint = sample();
    let sunk = verify(&joint).expect("countersunk").resilience.clamp_length;
    let kind = &mut joint.fasteners[0];
    let engaged = kind.length_below_bearing() - sunk;
    kind.head_kind = HeadKind::Hexagon;
    kind.countersunk = None;
    kind.head_diameter = 14.63;
    kind.bolt_length = 15.0 + engaged;
    joint
}

fn near(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

fn found(joint: &Joint, kind: IssueKind) -> bool {
    validate(joint).iter().any(|issue| issue.kind == kind)
}

#[test]
fn the_sample_validates_and_calculates() {
    let joint = sample();
    let issues = validate(&joint);
    assert!(issues.is_empty(), "{issues:?}");
    let result = verify(&joint).expect("verification");
    assert!(result.checks.head_capacity.is_some());
}

/// l_SK = 0.4 d after Eq. (31); the clamp length starts at the depth where
/// the cone has the mean diameter 15.11 mm of the bearing ring, 4.195 mm.
#[test]
fn head_length_and_clamp_length_of_the_cone() {
    let result = verify(&sample()).expect("verification");
    near(result.resilience.pieces.head.length, 4.0, 1e-12);
    near(result.resilience.clamp_length, 15.0 - 4.195, 1e-12);
    near(result.resilience.bearing, 15.11, 1e-12);
}

/// M_A = F_Mzul (0.16 P + 0.58 d_2 mu_G + D_Km / 2 mu_K / sin 45 deg) with
/// d_2 = 9.026 mm and D_Km = 15.11 mm.
#[test]
fn the_torque_takes_the_friction_on_the_cone() {
    let result = verify(&sample()).expect("verification");
    let preload = result.preload.permitted;
    let thread_share = 0.16 * 1.5 + 0.58 * 9.026 * 0.12;
    let head_share = 15.11 / 2.0 * 0.12 / (PI / 4.0).sin();
    near(
        result.preload.torque,
        preload * (thread_share + head_share),
        1e-9,
    );
}

/// p = F / (pi/4 (19.22^2 - 11^2)) on the projected ring of the cone.
#[test]
fn the_pressure_acts_on_the_projected_cone_ring() {
    let result = verify(&sample()).expect("verification");
    let area = PI / 4.0 * (19.22 * 19.22 - 11.0 * 11.0);
    let head = &result.checks.bearings[0];
    assert_eq!(head.face, Face::HeadInCountersink);
    near(head.area, area, 1e-12);
    near(
        head.pressure_assembly,
        result.preload.permitted / area,
        1e-12,
    );
}

/// The head carries 48.3 kN of Table 5 for 10.9; the thread 1040 A_s.
#[test]
fn the_head_capacity_follows_table_5() {
    let result = verify(&sample()).expect("verification");
    let capacity = result.checks.head_capacity.expect("countersunk");
    let stress_area = thread::coarse(10.0).expect("M10").stress_area();
    near(capacity.reduced, 48_300.0, 1e-12);
    assert!(capacity.tabled);
    near(capacity.full, 1040.0 * stress_area, 1e-12);
    near(capacity.bolt_load, result.checks.bolt_load, 1e-12);
    near(capacity.safety, 48_300.0 / result.checks.bolt_load, 1e-12);
    assert!(verify(&hexagon()).unwrap().checks.head_capacity.is_none());
}

#[test]
fn a_countersunk_head_takes_no_counterbore_and_no_washer() {
    let mut joint = sample();
    joint.fasteners[0].counterbore = Some(Counterbore {
        depth: 5.0,
        diameter: 25.0,
    });
    assert!(found(&joint, IssueKind::CountersinkFitting));
    let mut joint = sample();
    joint.fasteners[0].washer_head = Some(Washer::for_size(10.0, 700.0));
    assert!(found(&joint, IssueKind::CountersinkFitting));
}

#[test]
fn countersink_sizes_are_checked() {
    let mut joint = sample();
    joint.fasteners[0].countersunk = None;
    assert!(found(&joint, IssueKind::CountersinkMissing));
    let mut joint = sample();
    joint.bodies[1].thickness = 6.0;
    assert!(found(&joint, IssueKind::CountersinkDepth));
    let mut joint = sample();
    if let Some(head) = joint.fasteners[0].countersunk.as_mut() {
        head.sink_diameter = 18.0;
    }
    assert!(found(&joint, IssueKind::CountersinkDiameter));
    let mut joint = sample();
    if let Some(head) = joint.fasteners[0].countersunk.as_mut() {
        head.head_min = 10.0;
    }
    assert!(found(&joint, IssueKind::CountersinkSize));
}

fn line(name: &str, result: &Verification) {
    let resilience = &result.resilience;
    println!(
        "{name}: F_Mzul {:.0} N, M_A {:.2} Nm, p_M {:.1} MPa, l_K {:.3} mm, d_W {:.2} mm, \
         delta_S {:.4e}, delta_P {:.4e} mm/N, Phi_K {:.4}",
        result.preload.permitted,
        result.preload.torque / 1000.0,
        result.checks.bearings[0].pressure_assembly,
        resilience.clamp_length,
        resilience.bearing,
        resilience.bolt,
        resilience.parts,
        resilience.load_factor,
    );
}

/// The countersunk joint clamps less length than the hexagon one, so its
/// clamped parts are stiffer; the friction on the cone raises the torque.
#[test]
fn countersunk_and_hexagon_joints_compare() {
    let sunk = verify(&sample()).expect("countersunk");
    let flat = verify(&hexagon()).expect("hexagon");
    line("countersunk", &sunk);
    line("hexagon", &flat);
    near(sunk.preload.permitted, flat.preload.permitted, 1e-12);
    assert!(sunk.preload.torque > flat.preload.torque);
    assert!(sunk.resilience.parts < flat.resilience.parts);
    assert!(sunk.resilience.bolt < flat.resilience.bolt);
}
