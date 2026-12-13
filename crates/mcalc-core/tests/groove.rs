// MCalc - crates/mcalc-core/tests/groove.rs
// Tests of the ring groove: its checks and its place outside the model calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::coverage::{limits, Limit};
use mcalc_core::groove::Groove;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{validate, IssueKind};

fn sample() -> Joint {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    Project::load(&root.join("flange-groove.mcalc"))
        .expect("sample")
        .joint
}

fn kinds(joint: &Joint) -> Vec<IssueKind> {
    validate(joint).iter().map(|issue| issue.kind).collect()
}

fn groove_kinds(joint: &Joint) -> Vec<IssueKind> {
    let of_groove = |kind: &IssueKind| format!("{kind:?}").contains("Groove");
    kinds(joint).into_iter().filter(of_groove).collect()
}

#[test]
fn the_sample_groove_passes_and_needs_the_fem_calculation() {
    let joint = sample();
    assert_eq!(groove_kinds(&joint), Vec::new());
    let name = joint.bodies[0].name.clone();
    assert!(limits(&joint).contains(&Limit::Groove(name)));
}

#[test]
fn a_groove_through_the_holes_is_named_with_the_bolt() {
    let mut joint = sample();
    joint.bodies[0].groove = Some(Groove {
        diameter: 180.0,
        width: 4.0,
        depth: 2.0,
        force: 0.0,
        ring: None,
    });
    let found = validate(&joint);
    let cut = found
        .iter()
        .filter(|issue| issue.kind == IssueKind::GrooveBolt);
    assert_eq!(cut.count(), joint.bolts().len());
}

#[test]
fn a_groove_beyond_the_outline_or_in_the_bore_is_found() {
    let mut joint = sample();
    let mut groove = joint.bodies[0].groove.expect("groove");
    groove.diameter = 219.0;
    joint.bodies[0].groove = Some(groove);
    assert_eq!(groove_kinds(&joint), vec![IssueKind::GrooveOutside]);
    groove.diameter = 161.0;
    joint.bodies[0].groove = Some(groove);
    assert!(groove_kinds(&joint).contains(&IssueKind::GrooveOutside));
}

#[test]
fn depth_size_force_and_the_last_body_are_checked() {
    let mut joint = sample();
    let groove = joint.bodies[0].groove.expect("groove");
    joint.bodies[0].groove = Some(Groove {
        depth: 22.0,
        ..groove
    });
    assert_eq!(groove_kinds(&joint), vec![IssueKind::GrooveDepth]);
    joint.bodies[0].groove = Some(Groove {
        width: 0.0,
        ..groove
    });
    assert_eq!(groove_kinds(&joint), vec![IssueKind::GrooveSize]);
    joint.bodies[0].groove = Some(Groove {
        force: -1.0,
        ..groove
    });
    assert_eq!(groove_kinds(&joint), vec![IssueKind::GrooveForce]);
    joint.bodies[0].groove = None;
    joint.bodies[1].groove = Some(groove);
    assert_eq!(groove_kinds(&joint), vec![IssueKind::GrooveTop]);
}
