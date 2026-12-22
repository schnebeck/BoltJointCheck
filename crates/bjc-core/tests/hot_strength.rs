// BoltJointCheck - crates/bjc-core/tests/hot_strength.rs
// Strength of the bolt at its operating temperature.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::StrengthClass;
use bjc_core::calc::single::{verify, Verification};
use bjc_core::data::hot_strength::{hot_proof_stress, limit};
use bjc_core::data::strength::proof_stress;
use bjc_core::model::Joint;
use bjc_core::validate::{validate, IssueKind};
use bjc_core::yielding::BeyondYield;

fn verified(joint: &Joint) -> Verification {
    verify(joint).expect("verification")
}

fn kinds(joint: &Joint) -> Vec<IssueKind> {
    validate(joint).iter().map(|issue| issue.kind).collect()
}

/// DIN EN 10269, Tables 6 and 7, against VDI 2230 Blatt 1, Table A10.
#[test]
fn the_materials_have_the_values_of_both_standards() {
    let cases = [
        (StrengthClass::CrMo25, 400.0, 304.0),
        (StrengthClass::CrMoV21, 300.0, 460.0),
        (StrengthClass::CrMoV40, 600.0, 293.0),
        (StrengthClass::X22CrMoV, 500.0, 335.0),
        (StrengthClass::X5CrNi, 200.0, 127.0),
        (StrengthClass::X6NiCrTi, 500.0, 490.0),
        (StrengthClass::NiCr20TiAl, 200.0, 568.0),
    ];
    for (class, temperature, expected) in cases {
        assert_eq!(hot_proof_stress(class, 12.0, temperature), Some(expected));
    }
    let between = hot_proof_stress(StrengthClass::CrMo25, 12.0, 425.0);
    assert_eq!(between, Some((304.0 + 275.0) / 2.0));
}

#[test]
fn no_strength_grows_with_the_temperature() {
    for class in StrengthClass::ALL {
        for d in [12.0, 24.0] {
            let mut last = proof_stress(class, d);
            let steps = (limit(class, d) / 10.0) as usize;
            for step in 0..=steps {
                let hot = hot_proof_stress(class, d, 10.0 * step as f64).expect("known");
                assert!(hot <= last + 1e-9, "{class:?} at {step}");
                last = hot;
            }
            assert_eq!(hot_proof_stress(class, d, limit(class, d) + 1.0), None);
        }
    }
}

/// DIN EN ISO 3506-1, Table A.1: 80 % of 450 MPa at 200 degC; class 8.8
/// keeps its strength up to 150 degC.
#[test]
fn the_classes_follow_their_standards() {
    let stainless = hot_proof_stress(StrengthClass::A2Class70, 12.0, 200.0);
    assert!((stainless.expect("known") - 360.0).abs() < 1e-9);
    assert_eq!(
        hot_proof_stress(StrengthClass::Class88, 12.0, 150.0),
        Some(640.0)
    );
    assert_eq!(hot_proof_stress(StrengthClass::Class88, 12.0, 151.0), None);
    // No values in the heat: titanium, and 42CrMo4 above 60 mm.
    assert_eq!(limit(StrengthClass::TiAl6V4, 12.0), 20.0);
    assert_eq!(limit(StrengthClass::CrMo42, 64.0), 20.0);
}

#[test]
fn a_hot_bolt_yields_and_shears_earlier() {
    let mut joint = Joint::example();
    joint.fasteners[0].strength = StrengthClass::CrMoV40;
    joint.fasteners[0].modulus_hot = Some(joint.fasteners[0].modulus_bolt);
    let cold = verified(&joint);
    joint.fasteners[0].temperature = 400.0;
    for body in &mut joint.bodies {
        body.temperature = 400.0;
        body.modulus_hot = Some(body.material.modulus);
        body.material.expansion = joint.fasteners[0].expansion;
    }
    let hot = verified(&joint);
    let share = 554.0 / 700.0;
    let ratio = hot.checks.yield_safety / cold.checks.yield_safety;
    assert!((ratio - share).abs() < 1e-9, "{ratio}");
    assert_eq!(hot.preload.permitted, cold.preload.permitted);
    let [before, after] = [cold, hot].map(|found| found.checks.shear.expect("shear").strength);
    assert!((after / before - share).abs() < 1e-9);
    joint.fasteners[0].proof_stress_hot = Some(350.0);
    let own = verified(&joint);
    assert_eq!(own.checks.proof_stress, 350.0);
}

#[test]
fn the_input_check_names_what_the_strength_lacks() {
    let mut joint = Joint::example();
    joint.fasteners[0].temperature = 200.0;
    assert!(kinds(&joint).contains(&IssueKind::BoltTemperature));
    joint.fasteners[0].proof_stress_hot = Some(500.0);
    assert!(!kinds(&joint).contains(&IssueKind::BoltTemperature));
    assert!(!kinds(&joint).contains(&IssueKind::YieldHot));
    joint.fasteners[0].beyond_yield = Some(BeyondYield::for_friction(0.12));
    assert!(kinds(&joint).contains(&IssueKind::YieldHot));
    joint.fasteners[0].proof_stress_hot = Some(0.0);
    assert!(kinds(&joint).contains(&IssueKind::HotProofStress));
    joint.fasteners[0].proof_stress_hot = None;
    joint.fasteners[0].strength = StrengthClass::CrMoV40;
    joint.fasteners[0].temperature = 400.0;
    let found = kinds(&joint);
    assert!(!found.contains(&IssueKind::BoltTemperature));
    assert!(found.contains(&IssueKind::BoltRelaxation));
}
