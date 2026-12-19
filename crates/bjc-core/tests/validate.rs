// BoltJointCheck - crates/bjc-core/tests/validate.rs
// Tests of the geometry check.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fastener::Fastener;
use bjc_core::model::{Joint, ShapeKind};
use bjc_core::validate::{has_errors, validate, IssueKind};

fn kinds(joint: &Joint) -> Vec<IssueKind> {
    validate(joint).iter().map(|issue| issue.kind).collect()
}

#[test]
fn example_joint_is_clean() {
    assert!(validate(&Joint::example()).is_empty());
}

#[test]
fn empty_joint_is_rejected() {
    let issues = validate(&Joint::default());
    assert!(has_errors(&issues));
    let found: Vec<IssueKind> = issues.iter().map(|issue| issue.kind).collect();
    assert!(found.contains(&IssueKind::NoBodies));
    assert!(found.contains(&IssueKind::NoBolts));
}

#[test]
fn bolt_outside_a_body_is_named() {
    let mut joint = Joint::example();
    joint.patterns[0].z = -98.0;
    let issues = validate(&joint);
    assert_eq!(issues.len(), 2);
    assert_eq!(issues[0].kind, IssueKind::BoltOutsideBody);
    assert_eq!(issues[0].subject, "S1");
    assert_eq!(issues[0].other, "P1");
}

#[test]
fn bolt_in_the_bore_of_a_ring_is_outside() {
    let mut joint = Joint::example();
    joint.bodies[1].shape = ShapeKind::Ring;
    joint.bodies[1].size_a = 300.0;
    joint.bodies[1].size_b = 180.0;
    assert_eq!(kinds(&joint), vec![IssueKind::BoltOutsideBody; 4]);
}

#[test]
fn overlapping_bolts_are_reported_once() {
    let mut joint = Joint::example();
    joint.patterns[1].z = -70.0;
    assert_eq!(kinds(&joint), vec![IssueKind::BoltOverlap]);
}

#[test]
fn mixed_nominal_diameters_are_a_warning() {
    let mut joint = Joint::example();
    let mut small = Fastener::example();
    small.name = "M10".to_string();
    small.diameter = 10.0;
    small.pitch = 1.5;
    assert!(small.apply_standard_sizes());
    joint.fasteners.push(small);
    assert!(validate(&joint).is_empty());
    joint.patterns[2].fastener = 1;
    assert_eq!(kinds(&joint), vec![IssueKind::MixedDiameters]);
    assert!(!has_errors(&validate(&joint)));
}

#[test]
fn a_pattern_without_its_fastener_type_is_an_error() {
    let mut joint = Joint::example();
    joint.patterns[1].fastener = 3;
    let issues = validate(&joint);
    assert_eq!(kinds(&joint), vec![IssueKind::FastenerMissing]);
    assert_eq!(issues[0].subject, "S2");
    assert!(has_errors(&issues));
}

#[test]
fn bad_sizes_are_errors_and_missing_loads_a_warning() {
    let mut joint = Joint::example();
    joint.bodies[0].thickness = 0.0;
    joint.loads.clear();
    let issues = validate(&joint);
    assert!(has_errors(&issues));
    let found: Vec<IssueKind> = issues.iter().map(|issue| issue.kind).collect();
    assert!(found.contains(&IssueKind::NoLoads));
    assert!(found.contains(&IssueKind::BodySize));

    let mut unloaded = Joint::example();
    unloaded.loads.clear();
    assert!(!has_errors(&validate(&unloaded)));
}
