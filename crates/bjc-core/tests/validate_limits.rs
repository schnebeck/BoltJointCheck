// BoltJointCheck - crates/bjc-core/tests/validate_limits.rs
// Input that lies outside what the guideline and the standards state.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::{JointKind, StrengthClass};
use bjc_core::calc::single::fatigue::fatigue;
use bjc_core::calc::single::verify;
use bjc_core::data::thread;
use bjc_core::eccentric::Eccentric;
use bjc_core::introduction::{Introduction, LoadCase};
use bjc_core::model::Joint;
use bjc_core::project::{Project, ProjectError};
use bjc_core::shearing::BoltRow;
use bjc_core::validate::{validate, IssueKind};

fn raised(joint: &Joint, kind: IssueKind) -> bool {
    validate(joint).iter().any(|issue| issue.kind == kind)
}

/// The nut of M12 is 10.8 mm high: with 35 mm clamped the bolt needs
/// 45.8 mm.
#[test]
fn a_bolt_that_ends_inside_the_nut_is_named_and_fails() {
    let mut joint = Joint::example();
    joint.fasteners[0].bolt_length = 45.0;
    assert!(raised(&joint, IssueKind::NutPartly));
    assert_eq!(verify(&joint).unwrap().checks.nut_carries, Some(false));
    joint.fasteners[0].bolt_length = 46.0;
    assert!(!raised(&joint, IssueKind::NutPartly));
    assert_eq!(verify(&joint).unwrap().checks.nut_carries, Some(true));
}

/// VDI 2230 Blatt 1, 5.2.2.2: a tapped thread joint takes SV 1, 2 or 4.
#[test]
fn a_tapped_joint_has_three_joint_types() {
    let refused = |kind: JointKind| {
        LoadCase::ALL.map(|case| {
            let mut joint = Joint::example();
            joint.assembly.joint_kind = kind;
            joint.assembly.introduction = Introduction::Table {
                case,
                offset: 0.0,
                lever: 0.0,
            };
            raised(&joint, IssueKind::IntroductionTapped)
        })
    };
    assert_eq!(refused(JointKind::Through), [false; 6]);
    let tapped = refused(JointKind::Tapped);
    assert_eq!(tapped, [false, false, true, false, true, true]);
}

#[test]
fn strengths_end_at_the_range_of_their_standard() {
    let mut joint = Joint::example();
    joint.fasteners[0].diameter = 42.0;
    joint.fasteners[0].strength = StrengthClass::Class109;
    assert!(raised(&joint, IssueKind::StrengthRange));
    joint.fasteners[0].strength = StrengthClass::CrMo42;
    assert!(!raised(&joint, IssueKind::StrengthRange));
}

/// 5.5.3: the fine thread of a bolt 12.9 endures up to 30 % less.
#[test]
fn a_fine_thread_endures_less() {
    let mut joint = Joint::example();
    joint.assembly.load_ratio = 0.0;
    joint.fasteners[0].strength = StrengthClass::Class129;
    let strength = |joint: &Joint| {
        let fastener = &joint.fasteners[0];
        let thread = thread::lookup(fastener.diameter, fastener.pitch).expect("thread");
        fatigue(fastener, &thread, 1100.0, [0.0, 1.0]).strength
    };
    let coarse = strength(&joint);
    assert!(!raised(&joint, IssueKind::FineThreadFatigue));
    joint.fasteners[0].pitch = 1.25;
    assert!(raised(&joint, IssueKind::FineThreadFatigue));
    assert!((strength(&joint) - 0.7 * coarse).abs() < 1e-9);
    joint.assembly.load_ratio = 1.0;
    assert!(!raised(&joint, IssueKind::FineThreadFatigue));
}

#[test]
fn a_shear_row_needs_bolts_and_a_pitch() {
    let mut joint = Joint::example();
    let row = |count: f64, pitch: f64| Some(BoltRow { count, pitch });
    for (row, expected) in [
        (row(0.0, 50.0), true),
        (row(3.0, 0.0), true),
        (row(3.0, 50.0), false),
    ] {
        joint.fasteners[0].shearing.row = row;
        assert_eq!(raised(&joint, IssueKind::ShearRow), expected);
    }
}

/// With the bolt 10 mm off the middle of an interface 40 mm wide the edge
/// across from the bolt has no pressure under the preload alone, 5.3.2.
#[test]
fn clamping_can_open_the_far_edge() {
    let mut joint = Joint::example();
    let values = |near: f64, far: f64| Eccentric {
        load_distance: Some(5.0),
        edge_load: Some(near),
        edge_far: Some(far),
        breadth: Some(40.0),
        ..Eccentric::default()
    };
    joint.fasteners[0].eccentric = Some(values(10.0, 30.0));
    assert!(raised(&joint, IssueKind::EccentricOpens));
    joint.fasteners[0].eccentric = Some(values(18.0, 22.0));
    assert!(!raised(&joint, IssueKind::EccentricOpens));
}

/// An entry that the program does not know would change the joint.
#[test]
fn a_document_with_an_unknown_entry_stays_closed() {
    let project = Project::new(Joint::example(), Vec::new());
    let text = project.to_text().expect("text");
    let later = text.replacen("load_ratio", "later_option = true\nload_ratio", 1);
    assert_ne!(text, later);
    let found = Project::from_text(&later);
    assert!(
        matches!(&found, Err(ProjectError::Unknown(detail)) if detail.contains("later_option")),
        "{found:?}"
    );
}
