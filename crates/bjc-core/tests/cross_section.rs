// BoltJointCheck - crates/bjc-core/tests/cross_section.rs
// Tests for the cross-section setting of the held face in the project file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fem::CrossSection;
use bjc_core::model::Joint;
use bjc_core::project::Project;

#[test]
fn the_cross_section_is_held_unless_the_file_says_otherwise() {
    let project = Project::new(Joint::example(), Vec::new());
    let text = project.to_text().expect("text");
    assert!(!text.contains("cross_section"), "{text}");
    let read = Project::from_text(&text).expect("project");
    assert_eq!(read.joint.fem.cross_section, CrossSection::Held);
}

#[test]
fn a_free_cross_section_survives_the_file() {
    let mut project = Project::new(Joint::example(), Vec::new());
    project.joint.fem.cross_section = CrossSection::Free;
    let text = project.to_text().expect("text");
    assert!(text.contains("cross_section = \"free\""), "{text}");
    let read = Project::from_text(&text).expect("project");
    assert_eq!(read.joint.fem, project.joint.fem);
}
