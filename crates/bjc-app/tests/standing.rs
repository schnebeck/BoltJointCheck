// BoltJointCheck - crates/bjc-app/tests/standing.rs
// What the verdict claims with the loads of the finite element model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::i18n::tr;
use bjc_app::proofs::{Found, Proof};
use bjc_app::standing::{judge, of_check, of_joint, Control, Standing};
use bjc_app::verdict::{Outcome, Verdict};
use bjc_core::assembly::HeadKind;
use bjc_core::coverage::Limit;
use bjc_core::fastener::Fastener;

const CHECKS: usize = 6;

fn verdict(outcome: Outcome) -> Verdict {
    Verdict {
        outcome,
        headline: "start".to_string(),
        lines: Vec::new(),
        details: Vec::new(),
        checks: CHECKS,
        warned: 0,
    }
}

fn lifted() -> Vec<Limit> {
    vec![Limit::LiftOff("M12".to_string(), 2.0, 1.0)]
}

fn countersunk() -> Vec<Limit> {
    vec![Limit::MixedDiameters, Limit::Countersunk("M8".to_string())]
}

#[test]
fn a_covered_joint_stays_green_only_with_its_control() {
    let found = judge(verdict(Outcome::Passed), &[], &Control::Holds, &[]);
    assert_eq!(found.outcome, Outcome::Passed);
    let short = Control::Differs(vec!["R8".to_string()]);
    for control in [short, Control::Missing] {
        let found = judge(verdict(Outcome::Passed), &[], &control, &[]);
        assert_eq!(found.outcome, Outcome::Warned, "{control:?}");
    }
}

#[test]
fn loads_of_the_model_without_proofs_never_give_green() {
    let found = judge(verdict(Outcome::Passed), &lifted(), &Control::Holds, &[]);
    assert_eq!(found.outcome, Outcome::Warned);
    assert_eq!(found.headline, tr("standing.unconfirmed"));
    assert!(found.lines[0].contains(&CHECKS.to_string()));
    assert!(found.details.iter().any(|line| line.contains("M12")));
}

fn proofs(last: Found) -> Vec<Proof> {
    let proof = |found: Found| Proof {
        name: "proof",
        found,
        value: "value".to_string(),
        allowed: "limit".to_string(),
    };
    vec![proof(Found::Holds), proof(Found::Holds), proof(last)]
}

#[test]
fn proven_loads_of_the_model_keep_the_verdict_of_the_checks() {
    let control = Control::Missing;
    let judged = |outcome: Outcome, last: Found| {
        judge(verdict(outcome), &lifted(), &control, &proofs(last)).outcome
    };
    assert_eq!(judged(Outcome::Passed, Found::Holds), Outcome::Passed);
    assert_eq!(judged(Outcome::Warned, Found::Holds), Outcome::Warned);
    for open in [Found::Fails, Found::Missing, Found::Pending] {
        assert_eq!(judged(Outcome::Passed, open), Outcome::Warned, "{open:?}");
    }
}

#[test]
fn proofs_do_not_lift_an_assumption() {
    let proofs = proofs(Found::Holds);
    let found = judge(
        verdict(Outcome::Passed),
        &countersunk(),
        &Control::Holds,
        &proofs,
    );
    assert_eq!(found.outcome, Outcome::Warned);
}

#[test]
fn a_covered_joint_needs_the_equilibrium_too() {
    let proofs = proofs(Found::Fails);
    let found = judge(verdict(Outcome::Passed), &[], &Control::Holds, &proofs);
    assert_eq!(found.outcome, Outcome::Warned);
}

#[test]
fn an_assumption_beyond_the_guideline_is_named() {
    let found = judge(
        verdict(Outcome::Passed),
        &countersunk(),
        &Control::Holds,
        &[],
    );
    assert_eq!(found.outcome, Outcome::Warned);
    assert_eq!(found.headline, tr("standing.assumed"));
    assert!(found.details.iter().any(|line| line.contains("M8")));
}

#[test]
fn a_failed_verification_stays_failed() {
    for limits in [Vec::new(), lifted(), countersunk()] {
        let found = judge(verdict(Outcome::Failed), &limits, &Control::Holds, &[]);
        assert_eq!(found.outcome, Outcome::Failed);
    }
}

#[test]
fn every_check_has_its_own_ground() {
    let mut kind = Fastener::example();
    let limits = countersunk();
    assert_eq!(of_joint(&limits), Standing::Assumption);
    assert_eq!(
        of_check("sym.yield_safety", &kind, &[]),
        Standing::Guideline
    );
    assert_eq!(
        of_check("sym.yield_safety", &kind, &limits),
        Standing::Model
    );
    assert_eq!(
        of_check("sym.nut_class", &kind, &limits),
        Standing::Guideline
    );
    assert_eq!(
        of_check("sym.pressure_safety", &kind, &limits),
        Standing::Model
    );
    kind.head_kind = HeadKind::Countersunk;
    let cone = of_check("sym.pressure_safety", &kind, &limits);
    assert_eq!(cone, Standing::Assumption);
}
