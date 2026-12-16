// MCalc - crates/mcalc-core/tests/endurance.rs
// Fatigue strength of threads rolled after heat treatment and of finite life.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::single::fatigue::Fatigue;
use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::calc::CalcKind;
use mcalc_core::data::strength::proof_stress;
use mcalc_core::data::thread::coarse;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{validate, IssueKind};

fn with(rolled_after: bool, cycles: Option<f64>) -> Joint {
    let mut joint = Joint::example();
    joint.fasteners[0].endurance.rolled_after = rolled_after;
    joint.fasteners[0].endurance.cycles = cycles;
    joint
}

fn fatigue(found: &Verification) -> Fatigue {
    found.checks.fatigue.expect("steel bolt")
}

fn assert_close(found: f64, expected: f64) {
    assert!(
        (found - expected).abs() <= 1e-9 * expected.abs(),
        "{found} != {expected}"
    );
}

#[test]
fn rolling_after_heat_treatment_raises_the_fatigue_limit() {
    let joint = with(true, None);
    let found = verify(&joint).expect("verification");
    let fastener = &joint.fasteners[0];
    let thread = coarse(fastener.diameter).expect("thread");
    let yield_load = proof_stress(fastener.strength, thread.d) * thread.stress_area();
    let ratio = joint.assembly.load_ratio;
    let mean = found.checks.additional_load * (1.0 + ratio) / 2.0;
    let expected = (mean + found.preload.permitted) / yield_load;
    let f = fatigue(&found);
    assert_close(f.mean_ratio.expect("SG"), expected);
    assert_close(f.strength, (2.0 - expected.max(0.3)) * f.before);
    assert!(f.strength > f.before);
    assert_close(found.checks.fatigue_limit.unwrap(), f.strength);
    let amplitude = found.checks.amplitude;
    assert_close(found.checks.fatigue_safety.unwrap(), f.strength / amplitude);
}

#[test]
fn finite_life_raises_the_strength_by_the_cycles() {
    let found = verify(&with(false, Some(1.0e5))).expect("verification");
    let f = fatigue(&found);
    assert_close(f.strength, f.before * 20.0_f64.powf(1.0 / 3.0));
    let endless = verify(&with(false, Some(3.0e6))).expect("verification");
    assert_eq!(fatigue(&endless).cycles, None);
    assert_close(fatigue(&endless).strength, f.before);
}

/// Few cycles: the strength of a rolled-after thread grows slower and may
/// not fall below the one rolled before, Eq. (174).
#[test]
fn rolled_after_never_falls_below_rolled_before_in_finite_life() {
    let found = verify(&with(true, Some(2.0e4))).expect("verification");
    let f = fatigue(&found);
    let before = f.before * 100.0_f64.powf(1.0 / 3.0);
    let after = f.after.expect("SG") * 100.0_f64.powf(1.0 / 6.0);
    assert!(after < before);
    assert_close(f.strength, before);
    let many = verify(&with(true, Some(1.0e6))).expect("verification");
    let f = fatigue(&many);
    assert_close(f.strength, f.after.expect("SG") * 2.0_f64.powf(1.0 / 6.0));
}

#[test]
fn too_few_cycles_are_an_error_and_the_default_is_not_saved() {
    let kinds = |joint: &Joint| -> Vec<IssueKind> {
        validate(joint)
            .into_iter()
            .map(|issue| issue.kind)
            .collect()
    };
    assert!(kinds(&with(false, Some(5000.0))).contains(&IssueKind::LoadCycles));
    assert!(!kinds(&with(false, Some(2.0e4))).contains(&IssueKind::LoadCycles));
    let text = Project::new(Joint::example(), vec![CalcKind::SingleBolt])
        .to_text()
        .expect("text");
    assert!(!text.contains("endurance"));
    let text = Project::new(with(true, Some(1.0e5)), vec![CalcKind::SingleBolt])
        .to_text()
        .expect("text");
    let back = Project::from_text(&text).expect("read back").joint;
    assert!(back.fasteners[0].endurance.rolled_after);
    assert_eq!(back.fasteners[0].endurance.cycles, Some(1.0e5));
}
