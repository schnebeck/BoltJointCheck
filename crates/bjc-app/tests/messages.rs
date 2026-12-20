// BoltJointCheck - crates/bjc-app/tests/messages.rs
// Tests of the texts of the findings of the plausibility checks.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::messages::issue_text;
use bjc_app::texts::plain_number;
use bjc_core::assembly::Counterbore;
use bjc_core::fastener::Fastener;
use bjc_core::model::{Joint, Layout, ShapeKind};
use bjc_core::validate::{validate, Issue, IssueKind};

fn finding(joint: &Joint, kind: IssueKind) -> Issue {
    let issues = validate(joint);
    let found = issues.into_iter().find(|issue| issue.kind == kind);
    found.unwrap_or_else(|| panic!("no finding {kind:?}"))
}

#[test]
fn swapped_ring_diameters_are_named_with_their_sizes() {
    let mut joint = Joint::example();
    let ring = &mut joint.bodies[0];
    ring.shape = ShapeKind::Ring;
    ring.size_a = 140.0;
    ring.size_b = 280.0;
    let text = issue_text(&finding(&joint, IssueKind::RingBore));
    assert!(text.contains(&joint.bodies[0].name));
    assert!(text.contains("a = 140\u{202f}mm"), "{text}");
    assert!(text.contains("b = 280\u{202f}mm"), "{text}");
}

#[test]
fn bolt_beside_the_body_is_named_with_its_edge_distance() {
    let mut joint = Joint::example();
    joint.patterns[0].x = 500.0;
    let issue = finding(&joint, IssueKind::BoltOutsideBody);
    assert!(issue.values[0] < 0.0);
    let text = issue_text(&issue);
    assert!(text.contains(&joint.patterns[0].name));
    assert!(text.contains(&plain_number(issue.values[0])), "{text}");
}

#[test]
fn every_finding_of_a_broken_joint_has_a_complete_text() {
    let mut joint = Joint::example();
    joint.bodies[1].material.modulus = 0.0;
    joint.bodies[1].x = 900.0;
    joint.patterns[0].layout = Layout::Circle {
        count: 0,
        diameter: 0.0,
        angle: 0.0,
    };
    joint.patterns[1].fastener = 7;
    joint.loads.clear();
    let fastener = &mut joint.fasteners[0];
    fastener.hole_diameter = 5.0;
    fastener.outer_diameter = 4.0;
    fastener.shank_length = 400.0;
    fastener.bolt_length = 1.0;
    fastener.counterbore = Some(Counterbore {
        depth: 0.0,
        diameter: 1.0,
    });
    let mut small = Fastener::example();
    small.diameter = 10.0;
    joint.fasteners.push(small);
    joint.patterns[2].fastener = 1;
    let issues = validate(&joint);
    assert!(issues.len() >= 10, "{issues:?}");
    let kinds: Vec<IssueKind> = issues.iter().map(|issue| issue.kind).collect();
    assert!(kinds.contains(&IssueKind::FastenerMissing));
    assert!(kinds.contains(&IssueKind::MixedDiameters));
    for issue in &issues {
        let text = issue_text(issue);
        assert!(!text.contains('{'), "{text}");
        assert!(!text.is_empty());
    }
    let short = finding(&joint, IssueKind::BoltTooShort);
    assert!(issue_text(&short).contains(&joint.fasteners[0].name));
}
