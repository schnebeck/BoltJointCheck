// BoltJointCheck - crates/bjc-core/tests/document.rs
// The document entries of a project file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::document::Document;
use bjc_core::model::Joint;
use bjc_core::project::Project;

#[test]
fn the_entries_round_trip() {
    let mut project = Project::new(Joint::example(), Vec::new());
    project.document = Document {
        project: "Press 7".to_string(),
        drawing: "P7-001".to_string(),
        ..Document::default()
    };
    let text = project.to_text().expect("text");
    assert!(text.contains("[document]"), "{text}");
    assert!(!text.contains("revision"), "{text}");
    assert_eq!(Project::from_text(&text), Ok(project));
}

#[test]
fn a_file_without_entries_has_no_section() {
    let project = Project::new(Joint::example(), Vec::new());
    let text = project.to_text().expect("text");
    assert!(!text.contains("document"), "{text}");
    assert_eq!(Project::from_text(&text), Ok(project));
}
