// BoltJointCheck - crates/bjc-core/tests/validate_fem.rs
// Tests for the findings on the settings of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fem::{BodyFace, Face};
use bjc_core::model::Joint;
use bjc_core::validate::{blocks_fem, has_errors, validate, IssueKind, Section};

fn kinds(joint: &Joint) -> Vec<IssueKind> {
    validate(joint).iter().map(|issue| issue.kind).collect()
}

fn face(body: usize) -> Option<BodyFace> {
    Some(BodyFace {
        body,
        face: Face::Outer,
    })
}

#[test]
fn settings_without_values_have_no_finding() {
    let issues = validate(&Joint::example());
    assert!(!blocks_fem(&issues));
}

#[test]
fn a_named_body_has_to_exist() {
    let mut joint = Joint::example();
    joint.fem.support = face(5);
    let issues = validate(&joint);
    let found = issues.iter().find(|issue| issue.kind == IssueKind::FemBody);
    let issue = found.expect("finding on the body");
    assert_eq!(issue.values, [6.0, 2.0]);
    assert_eq!(issue.kind.section(), Section::Fem);
}

#[test]
fn held_face_and_load_face_lie_on_different_bodies() {
    let mut joint = Joint::example();
    joint.fem.support = face(1);
    assert_eq!(kinds(&joint), vec![IssueKind::FemSameBody]);
    joint.fem.load = face(0);
    assert!(kinds(&joint).is_empty());
}

#[test]
fn a_joint_of_one_body_has_its_own_finding() {
    let mut joint = Joint::example();
    joint.bodies.truncate(1);
    assert!(kinds(&joint).contains(&IssueKind::FemOneBody));
    assert!(!kinds(&joint).contains(&IssueKind::FemSameBody));
}

#[test]
fn a_given_preload_is_positive() {
    let mut joint = Joint::example();
    joint.fem.preload = Some(0.0);
    assert_eq!(kinds(&joint), vec![IssueKind::FemPreload]);
    joint.fem.preload = Some(12_000.0);
    assert!(kinds(&joint).is_empty());
}

#[test]
fn findings_hold_only_the_finite_element_run_back() {
    let mut joint = Joint::example();
    joint.fem.preload = Some(-1.0);
    let issues = validate(&joint);
    assert!(blocks_fem(&issues));
    assert!(!has_errors(&issues));
}
