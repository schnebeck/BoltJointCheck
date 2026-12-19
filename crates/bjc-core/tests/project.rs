// BoltJointCheck - crates/bjc-core/tests/project.rs
// Tests of the project file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::ErrorKind;

use bjc_core::assembly::{HeadKind, JointKind, StrengthClass};
use bjc_core::calc::CalcKind;
use bjc_core::fem::{BoltModel, HeadCoupling};
use bjc_core::fem_solid::ThreadDiameter;
use bjc_core::fittings::{NutClass, Turned, Washer};
use bjc_core::model::{Joint, ShapeKind};
use bjc_core::project::{Project, ProjectError, FORMAT};

fn varied() -> Joint {
    let mut joint = Joint::example();
    joint.bodies[1].shape = ShapeKind::Ring;
    joint.bodies[1].size_b = 37.25;
    joint.patterns[2].name = "Bolt 3 (gro\u{df})".to_string();
    joint.loads[0].moment = [1.5e6, -0.125, 7.0];
    joint.assembly.joint_kind = JointKind::Tapped;
    joint.fasteners[0].head_kind = HeadKind::Socket;
    joint.fasteners[0].strength = StrengthClass::Class109;
    joint.fasteners[0].embedding = 0.0115;
    joint.fasteners[0].nut.class = NutClass::Class10;
    joint.fasteners[0].turned = Turned::Nut;
    joint.fasteners[0].washer_head = Some(Washer::for_size(12.0, 850.0));
    joint
}

#[test]
fn text_round_trip_keeps_every_value() {
    let project = Project::new(varied(), vec![CalcKind::SingleBolt]);
    let text = project.to_text().expect("text");
    assert_eq!(Project::from_text(&text), Ok(project));
}

#[test]
fn empty_joint_round_trips() {
    let project = Project::new(Joint::default(), Vec::new());
    let text = project.to_text().expect("text");
    assert_eq!(Project::from_text(&text), Ok(project));
}

#[test]
fn text_is_readable() {
    let text = Project::new(varied(), CalcKind::ALL.to_vec())
        .to_text()
        .expect("text");
    assert!(text.starts_with("format = 1\n"), "{text}");
    assert!(
        text.contains("calculations = [\"rigid_body\", \"single_bolt\", \"bedded_beam\"]"),
        "{text}"
    );
    assert!(text.contains("strength = \"10.9\""), "{text}");
    assert!(text.contains("name = \"Bolt 3 (gro\u{df})\""), "{text}");
    assert!(text.contains("[[joint.patterns]]"), "{text}");
    assert!(text.contains("[[joint.fasteners]]"), "{text}");
    assert!(text.contains("fastener = 0\n"), "{text}");
    assert!(text.contains("[joint.fasteners.washer_head]"), "{text}");
    assert!(text.contains("class = \"10\""), "{text}");
    assert!(!text.contains("washer_nut"), "{text}");
}

#[test]
fn other_format_is_named() {
    let text = Project::new(Joint::example(), Vec::new())
        .to_text()
        .expect("text")
        .replace("format = 1", "format = 7");
    assert_eq!(Project::from_text(&text), Err(ProjectError::Format(7)));
    assert_eq!(FORMAT, 1);
}

#[test]
fn broken_text_is_a_syntax_error() {
    for text in [
        "",
        "format = 1",
        "format = 1\njoint = 3",
        "no toml at all [",
    ] {
        let outcome = Project::from_text(text);
        assert!(
            matches!(outcome, Err(ProjectError::Syntax(_))),
            "{text}: {outcome:?}"
        );
    }
}

#[test]
fn number_that_is_not_finite_is_named_with_its_key() {
    let text = Project::new(Joint::example(), Vec::new())
        .to_text()
        .expect("text");
    let finite = "friction_interface = 0.15";
    assert_eq!(text.matches(finite).count(), 1, "{text}");
    for word in ["nan", "inf", "-inf"] {
        let broken = text.replace(finite, &format!("friction_interface = {word}"));
        let key = "joint.assembly.friction_interface".to_string();
        assert_eq!(Project::from_text(&broken), Err(ProjectError::Number(key)));
    }
}

#[test]
fn file_round_trip_and_missing_file() {
    let folder = std::env::temp_dir().join(format!(
        "boltjointcheck-project-test-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&folder).expect("folder");
    let path = folder.join("joint.bjc");
    let project = Project::new(varied(), CalcKind::ALL.to_vec());
    project.save(&path).expect("save");
    assert_eq!(Project::load(&path), Ok(project));
    std::fs::remove_dir_all(&folder).expect("cleanup");
    assert_eq!(
        Project::load(&path),
        Err(ProjectError::File(ErrorKind::NotFound))
    );
}

#[test]
fn bolt_model_is_written_only_when_it_departs_from_the_guideline() {
    let mut joint = Joint::example();
    let text = Project::new(joint.clone(), Vec::new())
        .to_text()
        .expect("text");
    assert!(!text.contains("bolt = \""), "{text}");
    joint.fem.bolt = BoltModel::Cylinder;
    let project = Project::new(joint, Vec::new());
    let text = project.to_text().expect("text");
    assert!(text.contains("bolt = \"cylinder\""), "{text}");
    assert_eq!(Project::from_text(&text).expect("project"), project);
}

#[test]
fn head_coupling_is_written_only_when_it_is_rigid() {
    let mut joint = Joint::example();
    let text = Project::new(joint.clone(), Vec::new())
        .to_text()
        .expect("text");
    assert!(!text.contains("coupling = \""), "{text}");
    joint.fem.coupling = HeadCoupling::Rigid;
    let project = Project::new(joint, Vec::new());
    let text = project.to_text().expect("text");
    assert!(text.contains("coupling = \"rigid\""), "{text}");
    assert_eq!(Project::from_text(&text).expect("project"), project);
}

#[test]
fn solid_bolt_settings_are_written_only_where_they_depart() {
    let mut joint = Joint::example();
    joint.fem.bolt = BoltModel::Solid;
    let text = Project::new(joint.clone(), Vec::new())
        .to_text()
        .expect("text");
    assert!(text.contains("bolt = \"solid\""), "{text}");
    assert!(!text.contains("[joint.fem.solid]"), "{text}");
    joint.fem.solid.thread = ThreadDiameter::Nominal;
    joint.fem.solid.divisions = Some(12);
    let project = Project::new(joint, Vec::new());
    let text = project.to_text().expect("text");
    assert!(text.contains("thread = \"nominal\""), "{text}");
    assert!(text.contains("divisions = 12"), "{text}");
    assert!(!text.contains("bearing = "), "{text}");
    assert!(!text.contains("head_height"), "{text}");
    assert_eq!(Project::from_text(&text).expect("project"), project);
}
