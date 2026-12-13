// MCalc - crates/mcalc-core/tests/adjoining.rs
// Tests for the adjoining structure: file format, place in the stack, findings.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use mcalc_core::adjoining::{side, span, Adjoining, Side};
use mcalc_core::fem::{BodyFace, Face};
use mcalc_core::model::{Joint, ShapeKind};
use mcalc_core::project::Project;
use mcalc_core::validate::{blocks_fem, has_errors, validate, Issue, IssueKind};

// The example has plates of 120 x 200 mm, 20 and 15 mm thick, with bolts
// at x = +-40 and z = +-75.
fn frame(wall: Option<f64>) -> Adjoining {
    Adjoining {
        size_a: 120.0,
        size_b: 200.0,
        x: 0.0,
        z: 0.0,
        height: 30.0,
        wall,
    }
}

fn with_frame(body: usize, wall: Option<f64>) -> Joint {
    let mut joint = Joint::example();
    joint.bodies[body].adjoining = Some(frame(wall));
    joint
}

fn found(joint: &Joint, kind: IssueKind) -> Option<Issue> {
    validate(joint).into_iter().find(|issue| issue.kind == kind)
}

#[test]
fn a_structure_survives_the_file() {
    let mut project = Project::new(with_frame(0, Some(5.0)), Vec::new());
    project.joint.bodies[1].adjoining = Some(frame(None));
    let text = project.to_text().expect("text");
    assert!(text.contains("[joint.bodies.adjoining]"), "{text}");
    let read = Project::from_text(&text).expect("project");
    assert_eq!(read.joint.bodies, project.joint.bodies);
}

#[test]
fn a_body_without_structure_writes_no_table() {
    let text = Project::new(Joint::example(), Vec::new())
        .to_text()
        .expect("text");
    assert!(!text.contains("adjoining"), "{text}");
}

#[test]
fn only_the_outer_bodies_have_a_free_face() {
    assert_eq!(side(0, 3), Some(Side::Below));
    assert_eq!(side(1, 3), None);
    assert_eq!(side(2, 3), Some(Side::Above));
}

#[test]
fn the_structure_grows_away_from_the_stack() {
    let mut joint = with_frame(0, Some(5.0));
    assert_eq!(span(&joint, 0), Some([-50.0, -20.0]));
    assert_eq!(span(&joint, 1), None);
    joint.bodies[1].adjoining = Some(frame(Some(5.0)));
    assert_eq!(span(&joint, 1), Some([15.0, 45.0]));
}

#[test]
fn the_cross_section_leaves_out_the_opening() {
    let tube = Adjoining {
        size_a: 100.0,
        wall: Some(10.0),
        ..frame(None)
    };
    let expected = PI * (50.0_f64.powi(2) - 40.0_f64.powi(2));
    assert!((tube.area(ShapeKind::Disc) - expected).abs() < 1e-9);
    let box_area = frame(Some(5.0)).area(ShapeKind::Rectangle);
    assert!((box_area - (120.0 * 200.0 - 110.0 * 190.0)).abs() < 1e-9);
}

#[test]
fn a_thin_frame_along_the_outline_is_no_finding() {
    let issues = validate(&with_frame(0, Some(5.0)));
    assert!(issues.is_empty(), "{issues:?}");
}

#[test]
fn every_finding_blocks_only_the_finite_element_calculation() {
    let mut joint = with_frame(0, Some(70.0));
    joint.bodies[1].adjoining = Some(frame(None));
    let issues = validate(&joint);
    assert!(blocks_fem(&issues), "{issues:?}");
    assert!(!has_errors(&issues), "{issues:?}");
}

#[test]
fn a_body_in_the_middle_takes_no_structure() {
    let mut joint = Joint::example();
    let mut middle = joint.bodies[1].clone();
    middle.adjoining = Some(frame(Some(5.0)));
    joint.bodies.insert(1, middle);
    let issue = found(&joint, IssueKind::FemAdjoiningMiddle).expect("finding");
    assert_eq!(issue.subject, "P2");
}

#[test]
fn a_structure_beyond_the_outline_is_refused() {
    let mut joint = with_frame(0, Some(5.0));
    let part = joint.bodies[0].adjoining.as_mut().expect("structure");
    part.x = 4.0;
    let issue = found(&joint, IssueKind::FemAdjoiningOutside).expect("finding");
    assert!((issue.values[0] - 4.0).abs() < 1e-9, "{issue:?}");
}

#[test]
fn a_wall_of_half_the_width_is_refused() {
    let issue = found(&with_frame(0, Some(60.0)), IssueKind::FemAdjoiningWall).expect("finding");
    assert_eq!(issue.values, [60.0, 60.0]);
    assert!(found(&with_frame(0, Some(59.0)), IssueKind::FemAdjoiningWall).is_none());
}

#[test]
fn a_structure_without_height_is_refused() {
    let mut joint = with_frame(1, Some(5.0));
    joint.bodies[1]
        .adjoining
        .as_mut()
        .expect("structure")
        .height = 0.0;
    assert!(found(&joint, IssueKind::FemAdjoiningSize).is_some());
}

#[test]
fn a_solid_structure_covers_the_bolts() {
    let issue = found(&with_frame(1, None), IssueKind::FemAdjoiningBolt).expect("finding");
    assert_eq!(issue.subject, "P2");
    assert_eq!(issue.other, "S1");
}

#[test]
fn a_face_of_a_missing_structure_is_refused() {
    let mut joint = with_frame(1, None);
    joint.bodies[1]
        .adjoining
        .as_mut()
        .expect("structure")
        .size_a = 60.0;
    joint.bodies[1]
        .adjoining
        .as_mut()
        .expect("structure")
        .size_b = 100.0;
    joint.fem.load = Some(BodyFace {
        body: 1,
        face: Face::AdjoiningInner,
    });
    assert!(found(&joint, IssueKind::FemFaceMissing).is_some());
    joint.fem.load = Some(BodyFace {
        body: 1,
        face: Face::End,
    });
    let issues = validate(&joint);
    assert!(issues.is_empty(), "{issues:?}");
    joint.fem.support = Some(BodyFace {
        body: 0,
        face: Face::AdjoiningOuter,
    });
    assert!(found(&joint, IssueKind::FemFaceMissing).is_some());
}

#[test]
fn the_end_of_a_structure_takes_the_loads_by_default() {
    let bottom = BodyFace {
        body: 0,
        face: Face::Bottom,
    };
    let top = BodyFace {
        body: 1,
        face: Face::Top,
    };
    let end = |body: usize| BodyFace {
        body,
        face: Face::End,
    };
    let joint = Joint::example();
    assert_eq!(joint.fem.load_face(&joint.bodies), top);
    let mut joint = with_frame(1, Some(5.0));
    assert_eq!(joint.fem.load_face(&joint.bodies), end(1));
    joint.bodies[0].adjoining = Some(frame(Some(5.0)));
    assert_eq!(joint.fem.load_face(&joint.bodies), end(1));
    joint.bodies[1].adjoining = None;
    assert_eq!(joint.fem.support_face(), bottom);
    assert_eq!(joint.fem.load_face(&joint.bodies), top);
    joint.fem.support = Some(top);
    assert_eq!(joint.fem.load_face(&joint.bodies), end(0));
}
