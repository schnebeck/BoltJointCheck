// BoltJointCheck - crates/bjc-core/tests/validate_sizes.rs
// Tests of the plausibility checks that compare two sizes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::{Counterbore, JointKind};
use bjc_core::model::{Joint, Layout, ShapeKind};
use bjc_core::validate::{validate, Issue, IssueKind, Section, Severity};

fn found(joint: &Joint, kind: IssueKind) -> Option<Issue> {
    validate(joint).into_iter().find(|issue| issue.kind == kind)
}

#[test]
fn a_ring_with_swapped_diameters_is_named_with_its_sizes() {
    let mut joint = Joint::example();
    joint.bodies[0].shape = ShapeKind::Ring;
    joint.bodies[0].size_a = 140.0;
    joint.bodies[0].size_b = 280.0;
    let issue = found(&joint, IssueKind::RingBore).expect("issue");
    assert_eq!(issue.subject, "P1");
    assert_eq!(issue.values, [140.0, 280.0]);
    assert_eq!(issue.kind.section(), Section::Bodies);
    // The ring has no outline; its bolts yield no findings of their own.
    let issues = validate(&joint);
    let outside = |issue: &&Issue| issue.kind == IssueKind::BoltOutsideBody;
    assert_eq!(issues.iter().filter(outside).count(), 0);
}

#[test]
fn a_body_beside_the_one_below_is_an_error() {
    let mut joint = Joint::example();
    joint.bodies[1].x = 500.0;
    let issue = found(&joint, IssueKind::BodyApart).expect("issue");
    assert_eq!([issue.subject.as_str(), issue.other.as_str()], ["P2", "P1"]);
}

#[test]
fn a_material_without_modulus_is_an_error() {
    let mut joint = Joint::example();
    joint.bodies[1].material.modulus = 0.0;
    assert!(found(&joint, IssueKind::BodyMaterial).is_some());
}

#[test]
fn a_hole_outside_the_material_names_distance_and_radius() {
    let mut joint = Joint::example();
    joint.patterns[0].x = -56.0;
    let issue = found(&joint, IssueKind::BoltOutsideBody).expect("issue");
    // The plate reaches to x = -60; the hole of 13.5 mm needs 6.75 mm.
    assert_eq!(issue.values, [4.0, 6.75]);
    assert_eq!(issue.kind.section(), Section::Bolts);
}

#[test]
fn heads_that_touch_are_a_warning_and_holes_that_touch_an_error() {
    let mut joint = Joint::example();
    joint.patterns[1].x = -40.0;
    joint.patterns[1].z = -60.0;
    let heads = found(&joint, IssueKind::HeadOverlap).expect("issue");
    assert_eq!(heads.kind.severity(), Severity::Warning);
    assert_eq!(heads.values, [15.0, 16.6]);
    joint.patterns[1].z = -65.0;
    let holes = found(&joint, IssueKind::BoltOverlap).expect("issue");
    assert_eq!(holes.kind.severity(), Severity::Error);
}

#[test]
fn a_pattern_needs_a_count_and_a_spacing() {
    let mut joint = Joint::example_row();
    joint.patterns[0].layout = Layout::Line {
        count: 0,
        spacing: 25.0,
        angle: 90.0,
    };
    assert!(found(&joint, IssueKind::PatternCount).is_some());
    joint.patterns[0].layout = Layout::Circle {
        count: 6,
        diameter: 0.0,
        angle: 0.0,
    };
    assert!(found(&joint, IssueKind::PatternSpacing).is_some());
}

#[test]
fn hole_head_and_outside_diameter_are_compared() {
    let mut joint = Joint::example();
    joint.fasteners[0].hole_diameter = 12.0;
    assert_eq!(
        found(&joint, IssueKind::HoleTooSmall)
            .expect("issue")
            .values,
        [12.0, 12.0]
    );
    joint.fasteners[0].hole_diameter = 17.0;
    assert_eq!(
        found(&joint, IssueKind::HeadTooSmall)
            .expect("issue")
            .values,
        [16.6, 17.0]
    );
    joint.fasteners[0].outer_diameter = 15.0;
    assert!(found(&joint, IssueKind::OuterTooSmall).is_some());
}

#[test]
fn bolt_and_shank_are_compared_with_the_clamp_length() {
    let mut joint = Joint::example();
    joint.fasteners[0].shank_length = 40.0;
    assert_eq!(
        found(&joint, IssueKind::ShankTooLong)
            .expect("issue")
            .values,
        [40.0, 35.0]
    );
    joint.fasteners[0].bolt_length = 30.0;
    assert_eq!(
        found(&joint, IssueKind::BoltTooShort)
            .expect("issue")
            .values,
        [30.0, 35.0]
    );
    // Tapped thread joint: 15 mm clamped, the first body is 20 mm thick.
    joint.assembly.joint_kind = JointKind::Tapped;
    joint.fasteners[0].shank_length = 5.0;
    joint.fasteners[0].bolt_length = 40.0;
    let long = found(&joint, IssueKind::BoltTooLong).expect("issue");
    assert_eq!(long.values, [25.0, 20.0]);
    assert_eq!(long.kind.severity(), Severity::Warning);
}

#[test]
fn a_counterbore_has_to_fit_body_and_head() {
    let mut joint = Joint::example();
    joint.fasteners[0].counterbore = Some(Counterbore {
        depth: 15.0,
        diameter: 16.0,
    });
    assert_eq!(
        found(&joint, IssueKind::CounterboreDepth)
            .expect("issue")
            .values,
        [15.0, 15.0]
    );
    assert_eq!(
        found(&joint, IssueKind::CounterboreDiameter)
            .expect("issue")
            .values,
        [16.0, 16.6]
    );
    joint.fasteners[0].counterbore = Some(Counterbore {
        depth: 5.0,
        diameter: 20.0,
    });
    joint.fasteners[0].shank_length = 10.0;
    assert!(validate(&joint).is_empty());
}

#[test]
fn a_chamfer_lies_between_hole_and_bearing_diameter() {
    let mut joint = Joint::example();
    let [hole, head] = [
        joint.fasteners[0].hole_diameter,
        joint.fasteners[0].head_diameter,
    ];
    joint.fasteners[0].chamfer = Some((hole + head) / 2.0);
    assert!(found(&joint, IssueKind::ChamferSize).is_none());
    for chamfer in [hole, head] {
        joint.fasteners[0].chamfer = Some(chamfer);
        let issue = found(&joint, IssueKind::ChamferSize).expect("issue");
        assert_eq!(issue.values, [chamfer, head]);
        assert_eq!(issue.kind.severity(), Severity::Error);
    }
}
