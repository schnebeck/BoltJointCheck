// MCalc - crates/mcalc-core/tests/stored_material.rs
// Tests of project files whose materials leave out the optional values.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::single::thermal::Thermal;
use mcalc_core::calc::single::verify;
use mcalc_core::material::NOT_GIVEN;
use mcalc_core::project::Project;
use mcalc_core::validate::{validate, IssueKind, Severity};

const TABLE_NAMES: &str = include_str!("../../../samples/vdi-2230-1-b1.mcalc");
const FREE_NAMES: &str = include_str!("../../../samples/bolt-pattern.mcalc");

/// The project text without the lines of the optional material values.
fn without_optional(text: &str) -> String {
    let optional = |line: &&str| line.starts_with("proof_stress") || line.starts_with("expansion");
    let kept: Vec<&str> = text.lines().filter(|line| !optional(line)).collect();
    kept.join("\n")
}

#[test]
fn known_names_take_the_values_of_the_table() {
    let project = Project::from_text(&without_optional(TABLE_NAMES)).expect("loads");
    let material = &project.joint.bodies[0].material;
    assert_eq!(material.name, "Cq 45");
    assert_eq!(material.proof_stress, 430.0);
    assert_eq!(material.expansion, 11.1);
    let issues = validate(&project.joint);
    assert!(issues
        .iter()
        .all(|issue| issue.kind.severity() != Severity::Error));
    assert!(verify(&project.joint).is_ok());
}

#[test]
fn unknown_names_leave_the_dependent_checks_out() {
    let project = Project::from_text(&without_optional(FREE_NAMES)).expect("loads");
    let material = &project.joint.bodies[0].material;
    assert_eq!(material.proof_stress, NOT_GIVEN);
    assert_eq!(material.expansion, NOT_GIVEN);
    assert_eq!(project.joint.bodies[0].temperature, 20.0);
    let issues = validate(&project.joint);
    assert!(issues
        .iter()
        .all(|issue| issue.kind.severity() != Severity::Error));
    let missing = issues
        .iter()
        .filter(|issue| issue.kind == IssueKind::ProofStressMissing);
    assert_eq!(missing.count(), project.joint.bodies.len());
    let found = verify(&project.joint).expect("calculates");
    let bearing = found.checks.shear.as_ref().and_then(|shear| shear.bearing);
    assert!(bearing.is_none());
}

#[test]
fn a_warm_body_without_expansion_keeps_the_preload() {
    let mut project = Project::from_text(&without_optional(FREE_NAMES)).expect("loads");
    project.joint.bodies[0].temperature = 80.0;
    let issues = validate(&project.joint);
    assert!(issues
        .iter()
        .any(|issue| issue.kind == IssueKind::ExpansionMissing));
    let found = verify(&project.joint).expect("calculates");
    assert_eq!(found.preload.thermal, Thermal::default());
}

#[test]
fn poisson_ratio_comes_from_the_table_or_is_that_of_steel() {
    let text = TABLE_NAMES.replace("name = \"Cq 45\"", "name = \"GJL-250\"");
    let project = Project::from_text(&text).expect("loads");
    assert_eq!(project.joint.bodies[0].material.poisson, 0.26);
    let project = Project::from_text(FREE_NAMES).expect("loads");
    assert_eq!(project.joint.bodies[0].material.poisson, 0.3);
    let saved = project.to_text().expect("writes");
    assert!(saved.contains("poisson = 0.3"));
}
