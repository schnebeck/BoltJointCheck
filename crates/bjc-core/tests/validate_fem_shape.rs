// BoltJointCheck - crates/bjc-core/tests/validate_fem_shape.rs
// Tests for the findings on shapes the finite element mesh cannot fill.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::Counterbore;
use bjc_core::model::Joint;
use bjc_core::validate::{blocks_fem, has_errors, validate, Issue, IssueKind};

// The example has plates of 120 x 200 mm with holes of 13.5 mm and bearing
// diameters of 16.6 mm.
const HALF_WIDTH: f64 = 60.0;
const HOLE: f64 = 13.5;

fn found(joint: &Joint, kind: IssueKind) -> Option<Issue> {
    validate(joint).into_iter().find(|issue| issue.kind == kind)
}

fn close(values: &[f64], expected: [f64; 2]) -> bool {
    let near = |index: usize| (values[index] - expected[index]).abs() < 1e-9;
    values.len() == 2 && near(0) && near(1)
}

fn sunk(joint: &mut Joint, diameter: f64, depth: f64) {
    joint.fasteners[0].counterbore = Some(Counterbore { depth, diameter });
}

#[test]
fn the_example_has_no_finding_on_its_shape() {
    let issues = validate(&Joint::example());
    assert!(issues.is_empty(), "{issues:?}");
}

#[test]
fn a_thin_wall_beside_a_hole_is_no_finding() {
    let mut joint = Joint::example();
    joint.patterns[0].x = -HALF_WIDTH + HOLE / 2.0 + 0.2;
    let issues = validate(&joint);
    assert!(!has_errors(&issues), "{issues:?}");
    assert!(!blocks_fem(&issues), "{issues:?}");
}

#[test]
fn a_bearing_over_the_edge_is_named_and_holds_nothing_back() {
    let mut joint = Joint::example();
    joint.patterns[0].x = -HALF_WIDTH + 8.2;
    let issues = validate(&joint);
    let kinds: Vec<IssueKind> = issues.iter().map(|issue| issue.kind).collect();
    assert!(kinds.contains(&IssueKind::HeadOverEdge));
    assert!(kinds.contains(&IssueKind::NutOverEdge));
    assert!(!blocks_fem(&issues));
}

#[test]
fn a_bearing_does_not_reach_into_the_hole_of_a_neighbour() {
    let mut joint = Joint::example();
    joint.patterns[3].x = -40.0 + HOLE + 1.0;
    assert!(found(&joint, IssueKind::FemBearingHole).is_some());
    joint.patterns[3].x = -40.0 + 16.0;
    assert!(found(&joint, IssueKind::FemBearingHole).is_none());
}

#[test]
fn a_bearing_ring_needs_a_width() {
    let mut joint = Joint::example();
    joint.fasteners[0].head_diameter = 14.0;
    joint.fasteners[0].nut.bearing_diameter = 14.5;
    let head = found(&joint, IssueKind::FemHeadWidth).expect("finding on the head");
    assert!(close(&head.values, [14.0, 14.85]), "{:?}", head.values);
    let nut = found(&joint, IssueKind::FemNutWidth).expect("finding on the nut");
    assert!(close(&nut.values, [14.5, 14.85]), "{:?}", nut.values);
    joint.fasteners[0].head_diameter = 15.0;
    joint.fasteners[0].nut.bearing_diameter = 15.0;
    assert!(found(&joint, IssueKind::FemHeadWidth).is_none());
    assert!(found(&joint, IssueKind::FemNutWidth).is_none());
}

#[test]
fn a_body_is_not_thinner_than_its_share_of_the_extent() {
    let mut joint = Joint::example();
    joint.bodies[0].thickness = 0.5;
    let issue = found(&joint, IssueKind::FemThinBody).expect("finding on the plate");
    assert!(close(&issue.values, [0.5, 0.8]), "{:?}", issue.values);
    joint.bodies[0].thickness = 0.8;
    assert!(found(&joint, IssueKind::FemThinBody).is_none());
}

#[test]
fn a_counterbore_lies_in_its_body_beside_the_others_and_has_a_floor() {
    let mut joint = Joint::example();
    sunk(&mut joint, 20.0, 5.0);
    assert!(!blocks_fem(&validate(&joint)));
    joint.patterns[0].x = -HALF_WIDTH + 10.1;
    assert!(!blocks_fem(&validate(&joint)), "a thin wall is no finding");
    joint.patterns[0].x = -HALF_WIDTH + 9.0;
    let out = found(&joint, IssueKind::FemSinkOut).expect("finding on the edge");
    assert!(close(&out.values, [1.0, 20.0]), "{:?}", out.values);
    joint.patterns[0].x = -40.0;
    joint.patterns[3].x = -40.0 + 19.0;
    let overlaps: Vec<Issue> = validate(&joint)
        .into_iter()
        .filter(|issue| issue.kind == IssueKind::FemSinkOverlap)
        .collect();
    assert_eq!(overlaps.len(), 1, "two counterbores are named once");
    assert!(
        close(&overlaps[0].values, [1.0, 20.0]),
        "{:?}",
        overlaps[0].values
    );
    joint.patterns[3].x = 40.0;
    sunk(&mut joint, 20.0, 0.2);
    let floor = found(&joint, IssueKind::FemThinFloor).expect("finding on the depth");
    assert!(close(&floor.values, [0.2, 0.4]), "{:?}", floor.values);
}

#[test]
fn two_counterbores_have_one_floor_or_a_step_between_them() {
    let mut joint = Joint::example();
    sunk(&mut joint, 20.0, 5.0);
    let mut second = joint.fasteners[0].clone();
    second.name = "M12 b".to_string();
    second.counterbore = Some(Counterbore {
        depth: 5.1,
        diameter: 20.0,
    });
    joint.fasteners.push(second);
    joint.patterns[1].fastener = 1;
    let step = found(&joint, IssueKind::FemSinkStep).expect("finding on the step");
    assert!(close(&step.values, [0.1, 0.4]), "{:?}", step.values);
    assert_eq!(
        [step.subject.as_str(), step.other.as_str()],
        ["M12", "M12 b"]
    );
    for depth in [5.0, 5.4] {
        joint.fasteners[1].counterbore = Some(Counterbore {
            depth,
            diameter: 20.0,
        });
        assert!(found(&joint, IssueKind::FemSinkStep).is_none());
    }
}
