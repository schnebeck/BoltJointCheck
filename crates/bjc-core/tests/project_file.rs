// BoltJointCheck - crates/bjc-core/tests/project_file.rs
// Writing a project file and the entries that go with the joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::PathBuf;

use bjc_core::calc::single::tables;
use bjc_core::model::Joint;
use bjc_core::project::Project;

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("bjc-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("folder");
    folder
}

#[test]
fn saving_replaces_the_file_and_leaves_nothing_beside_it() {
    let folder = folder("save");
    let path = folder.join("joint.bjc");
    fs::write(&path, "old").expect("old file");
    let project = Project::new(Joint::example(), Vec::new());
    project.save(&path).expect("saved");
    assert_eq!(Project::load(&path), Ok(project));
    assert_eq!(fs::read_dir(&folder).expect("folder").count(), 1);
    fs::remove_dir_all(&folder).expect("cleaned");
}

#[cfg(unix)]
#[test]
fn saving_through_a_link_keeps_the_link() {
    let folder = folder("link");
    let [file, link] = ["joint.bjc", "link.bjc"].map(|name| folder.join(name));
    fs::write(&file, "old").expect("old file");
    std::os::unix::fs::symlink(&file, &link).expect("link");
    let project = Project::new(Joint::example(), Vec::new());
    project.save(&link).expect("saved");
    assert!(fs::symlink_metadata(&link).expect("link").is_symlink());
    assert_eq!(Project::load(&file), Ok(project));
    fs::remove_dir_all(&folder).expect("cleaned");
}

#[test]
fn the_project_keeps_who_distributes_the_loads() {
    let mut project = Project::new(Joint::example(), Vec::new());
    let text = project.to_text().expect("text");
    assert!(!text.contains("finite_elements"));
    project.finite_elements = true;
    let text = project.to_text().expect("text");
    assert_eq!(Project::from_text(&text), Ok(project));
}

/// Two types of one name have tables that name different subjects.
#[test]
fn types_of_the_same_name_are_told_apart() {
    let mut joint = Joint::example();
    let copy = joint.copy_fastener(0).expect("copy");
    joint.fasteners[copy].name = joint.fasteners[0].name.clone();
    let mut pattern = joint.patterns[0].clone();
    pattern.fastener = copy;
    joint.patterns.push(pattern);
    assert_ne!(joint.fastener_label(0), joint.fastener_label(copy));
    let found = tables(&joint).expect("tables");
    let checks = found.iter().filter(|table| table.title == "table.checks");
    let subjects: Vec<&str> = checks.map(|table| table.subject.as_str()).collect();
    let labels = [joint.fastener_label(0), joint.fastener_label(copy)];
    assert_eq!(subjects, labels);
}
