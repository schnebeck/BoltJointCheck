// BoltJointCheck - crates/bjc-core/tests/joint_diagram.rs
// The joint diagram shows the forces of the checks.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::single::diagram::diagrams;
use bjc_core::calc::single::verify;
use bjc_core::model::Joint;
use bjc_core::project::Project;

const PATTERN: &str = include_str!("../../../samples/bolt-pattern.bjc");
const CYLINDER: &str = include_str!("../../../samples/vdi-2230-1-b1.bjc");

fn joint(text: &str) -> Joint {
    Project::from_text(text).expect("sample").joint
}

fn assert_close(actual: f64, expected: f64) {
    let bound = 1e-9 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= bound,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn both_states_carry_the_forces_of_the_checks() {
    for text in [PATTERN, CYLINDER] {
        let joint = joint(text);
        let found = verify(&joint).expect("result");
        let all = diagrams(&joint);
        assert_eq!(all.len(), 1);
        let diagram = &all[0];
        let residual = found.preload.demands.iter();
        let least = residual
            .map(|demand| demand.clamp_residual)
            .fold(f64::MAX, f64::min);
        assert_close(diagram.smallest.clamp(), least);
        assert_close(diagram.largest.bolt_load(), found.checks.bolt_load);
        let most = found.preload.demands.iter().map(|demand| demand.axial);
        assert_close(diagram.largest.axial(), most.fold(0.0, f64::max));
        assert!(diagram.smallest.preload < diagram.largest.preload);
    }
}

/// With a given load introduction factor both states split F_A alike:
/// F_SA = Phi F_A.
#[test]
fn a_given_factor_splits_the_load_by_phi() {
    let joint = joint(CYLINDER);
    let found = verify(&joint).expect("result");
    assert!(found.resilience.introduction.is_some());
    let factor = found.resilience.factor_bolt;
    let all = diagrams(&joint);
    for state in [&all[0].smallest, &all[0].largest] {
        assert_close(state.additional, factor * state.axial());
    }
}

#[test]
fn a_joint_without_a_result_has_no_diagram() {
    let mut joint = joint(PATTERN);
    joint.fasteners[0].pitch = 0.123;
    assert!(diagrams(&joint).is_empty());
}
