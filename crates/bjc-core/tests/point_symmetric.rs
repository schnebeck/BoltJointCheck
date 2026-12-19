// BoltJointCheck - crates/bjc-core/tests/point_symmetric.rs
// Bedded beam of a point-symmetric through-bolt joint, VDI 2230 Blatt 2, 6.4.5.2.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::JointKind;
use bjc_core::calc::bedded::distribute;
use bjc_core::model::Joint;

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9 * (1.0 + expected.abs()),
        "expected {expected}, got {actual}"
    );
}

/// The row of four bolts as a through-bolt joint, loaded at its end by a
/// force alone or by a moment alone.
fn row(point_symmetric: bool, force: f64, moment: f64) -> Joint {
    let mut joint = Joint::example_row();
    joint.assembly.joint_kind = JointKind::Through;
    joint.assembly.point_symmetric = point_symmetric;
    joint.loads[0].force = [0.0, force, 0.0];
    joint.loads[0].moment = [moment, 0.0, 0.0];
    joint
}

fn loads(joint: &Joint) -> Vec<f64> {
    distribute(joint).unwrap().loads
}

/// The force has the same sign for both beams: each bolt carries the mean
/// of its share and the share of its mirror image.
#[test]
fn a_force_spreads_as_the_mean_of_both_ends() {
    let plain = loads(&row(false, 6000.0, 0.0));
    let mixed = loads(&row(true, 6000.0, 0.0));
    let count = plain.len();
    for index in 0..count {
        near(
            mixed[index],
            0.5 * (plain[index] + plain[count - 1 - index]),
        );
    }
    near(mixed.iter().sum(), 6000.0);
}

/// The moment acts on the lower beam with the opposite sign.
#[test]
fn a_moment_turns_its_sign_on_the_lower_part() {
    let plain = loads(&row(false, 0.0, 2.0e5));
    let mixed = loads(&row(true, 0.0, 2.0e5));
    let count = plain.len();
    for index in 0..count {
        near(
            mixed[index],
            0.5 * (plain[index] - plain[count - 1 - index]),
        );
    }
}

/// A tapped thread joint has no lower part of its own.
#[test]
fn a_tapped_joint_ignores_the_symmetry() {
    let mut tapped = row(true, 6000.0, 0.0);
    tapped.assembly.joint_kind = JointKind::Tapped;
    let mut plain = tapped.clone();
    plain.assembly.point_symmetric = false;
    assert_eq!(loads(&tapped), loads(&plain));
}
