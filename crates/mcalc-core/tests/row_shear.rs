// MCalc - crates/mcalc-core/tests/row_shear.rs
// Transverse forces along a bolt row, VDI 2230 Blatt 2, 6.6.3.2.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::assembly::JointKind;
use mcalc_core::calc::rigid::distribute;
use mcalc_core::calc::row_shear::{stiffness_ratio, tapped_shares, through_shares};
use mcalc_core::model::Joint;
use mcalc_core::validate::{validate, IssueKind};

const FORCE: f64 = 8000.0;

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

/// The ends of the curve kappa = 0.1 in Figure 46: 1/6.1051 and
/// 1.4641/6.1051 of five bolts.
#[test]
fn a_tapped_row_rises_toward_the_load_introduction() {
    let shares = tapped_shares(5, 0.1);
    near(shares[0], 0.16380, 1e-5);
    near(shares[4], 0.23982, 1e-5);
    near(shares.iter().sum(), 1.0, 1e-12);
}

/// The curve kappa = 2.0 in Figure 47: (1 + 81)/242, (3 + 27)/242 and
/// 9/121 of five bolts.
#[test]
fn a_through_bolt_row_carries_most_at_both_ends() {
    let shares = through_shares(5, 2.0);
    near(shares[0], 0.33884, 1e-5);
    near(shares[1], 0.12397, 1e-5);
    near(shares[2], 0.07438, 1e-5);
    near(shares[4], shares[0], 1e-12);
}

/// kappa = t / ((1 + nu) w l_K), Eq. (67).
#[test]
fn the_stiffness_ratio_compares_pitch_and_plate() {
    near(stiffness_ratio(40.0, 0.3, 1.0, 20.0), 40.0 / 26.0, 1e-12);
}

/// Four tapped bolts at a pitch of 25 mm along z, the clamped plate 50 mm
/// thick; the load acts beyond the end at z = +37.5 mm.
fn pulled_row(uneven: bool) -> Joint {
    let mut joint = Joint::example_row();
    joint.loads[0].force = [0.0, 0.0, FORCE];
    joint.assembly.row_shear = uneven;
    joint
}

#[test]
fn the_bolt_next_to_the_load_carries_most() {
    let (_, even) = distribute(&pulled_row(false)).unwrap();
    let (_, loads) = distribute(&pulled_row(true)).unwrap();
    let ratio = stiffness_ratio(25.0, 0.3, 2.0, 50.0);
    let shares = tapped_shares(4, ratio);
    let along: Vec<f64> = loads.iter().map(|load| load.shear[1]).collect();
    near(along.iter().sum(), FORCE, 1e-6);
    near(along[3], shares[3] * FORCE, 1e-6);
    near(along[0], shares[0] * FORCE, 1e-6);
    for (load, plain) in loads.iter().zip(&even) {
        near(load.shear[0], 0.0, 1e-9);
        near(plain.shear[1], FORCE / 4.0, 1e-9);
    }
    let mut through = pulled_row(true);
    through.assembly.joint_kind = JointKind::Through;
    let (_, loads) = distribute(&through).unwrap();
    near(loads[0].shear[1], loads[3].shear[1], 1e-6);
    assert!(loads[0].shear[1] > FORCE / 4.0);
}

#[test]
fn bolts_off_a_line_keep_even_shares_and_a_warning() {
    let mut joint = Joint::example();
    joint.assembly.row_shear = true;
    let kinds: Vec<IssueKind> = validate(&joint).into_iter().map(|i| i.kind).collect();
    assert!(kinds.contains(&IssueKind::RowShearLine));
    assert!(!validate(&pulled_row(true))
        .iter()
        .any(|issue| issue.kind == IssueKind::RowShearLine));
}
