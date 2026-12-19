// BoltJointCheck - crates/bjc-core/tests/tilt_edge.rs
// Bending moments about a fixed axis at the edge of the interface, VDI 2230 Blatt 2, 6.3.1.4.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::rigid::distribute;
use bjc_core::calc::CalcError;
use bjc_core::model::{Joint, Pattern};

const MOMENT: f64 = 2.0e6;

fn near(actual: f64, expected: f64) {
    let tolerance = 1e-9 * (1.0 + expected.abs());
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

/// Plates of 120 x 200 mm around the origin, bolts at x = +-40 and
/// z = +-75, loaded by the moment `moment` alone.
fn plate(moment: [f64; 3], tilt_edge: bool) -> Joint {
    let mut joint = Joint::example();
    for load in &mut joint.loads {
        load.force = [0.0; 3];
        load.moment = [0.0; 3];
    }
    joint.loads[0].moment = moment;
    joint.assembly.tilt_edge = tilt_edge;
    joint
}

/// About the edge x = -60 the bolts stand 20 and 100 mm off the axis and
/// carry M d_i / sum d^2, Eq. (23); the edge takes their sum.
#[test]
fn a_moment_turns_about_the_pressed_edge() {
    let (_, loads) = distribute(&plate([0.0, 0.0, MOMENT], true)).unwrap();
    let squares = 2.0 * 20.0 * 20.0 + 2.0 * 100.0 * 100.0;
    for (load, x) in loads.iter().zip([-40.0, -40.0, 40.0, 40.0]) {
        near(load.axial, MOMENT * (x + 60.0) / squares);
    }
    let lever: f64 = loads
        .iter()
        .zip([20.0, 20.0, 100.0, 100.0])
        .map(|(l, d)| l.axial * d)
        .sum();
    near(lever, MOMENT);
    let (_, free) = distribute(&plate([0.0, 0.0, MOMENT], false)).unwrap();
    near(free[3].axial, MOMENT * 40.0 / (4.0 * 40.0 * 40.0));
    near(free[0].axial, -free[3].axial);
}

/// A moment the other way round presses the other edge.
#[test]
fn the_sign_of_the_moment_picks_the_edge() {
    let (_, loads) = distribute(&plate([0.0, 0.0, -MOMENT], true)).unwrap();
    let squares = 2.0 * 20.0 * 20.0 + 2.0 * 100.0 * 100.0;
    near(loads[0].axial, MOMENT * 100.0 / squares);
    near(loads[3].axial, MOMENT * 20.0 / squares);
}

/// A single bolt 25 mm from the edge carries M / 25 about its own line,
/// which it cannot carry about the centroid.
#[test]
fn a_single_bolt_carries_a_moment_against_the_edge() {
    let mut single = plate([MOMENT, 0.0, 0.0], true);
    single.patterns = vec![Pattern::single("S1", 40.0, 75.0)];
    let (_, loads) = distribute(&single).unwrap();
    near(loads[0].axial, MOMENT / 25.0);
    single.assembly.tilt_edge = false;
    assert_eq!(distribute(&single), Err(CalcError::TiltNotCarried));
}

/// Without a bending moment the edge changes nothing.
#[test]
fn a_force_alone_keeps_its_even_share() {
    let mut joint = plate([0.0; 3], true);
    joint.loads[0].force = [0.0, 4000.0, 0.0];
    joint.loads[0].point = [0.0, 0.0, 0.0];
    let (_, loads) = distribute(&joint).unwrap();
    for load in &loads {
        near(load.axial, 1000.0);
    }
}
