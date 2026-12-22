// BoltJointCheck - crates/bjc-app/tests/batch.rs
// Calculation of a project file without a window.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use bjc_app::batch::{from_arguments, job, FULFILLED, NOT_FULFILLED, NO_REPORT, USAGE};
use bjc_core::calc::CalcKind;
use bjc_core::model::Joint;
use bjc_core::project::Project;

fn words(given: &[&str]) -> Vec<OsString> {
    given.iter().map(OsString::from).collect()
}

fn folder(name: &str) -> PathBuf {
    let own = format!("boltjointcheck-batch-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(own);
    std::fs::create_dir_all(&folder).expect("folder");
    folder
}

fn run(folder: &std::path::Path, joint: Joint, output: &str) -> (i32, PathBuf) {
    let input = folder.join("joint.bjc");
    let project = Project::new(joint, vec![CalcKind::RigidBody, CalcKind::SingleBolt]);
    project.save(&input).expect("project");
    let output = folder.join(output);
    let mut call = words(&["boltjointcheck", "--report"]);
    call.extend([input.into_os_string(), output.clone().into_os_string()]);
    (from_arguments(&call), output)
}

#[test]
fn arguments_name_input_output_and_limit() {
    let call = words(&["bjc", "--report", "a.bjc", "b.csv", "--limit", "20"]);
    let found = job(&call).expect("job");
    assert_eq!(found.input, PathBuf::from("a.bjc"));
    assert_eq!(found.output, PathBuf::from("b.csv"));
    assert_eq!(found.limit, Duration::from_secs(20));
    for wrong in [
        &["bjc", "--report", "a.bjc"][..],
        &["bjc", "--report", "a.bjc", "b.txt"],
        &["bjc", "--report", "a.bjc", "b.pdf", "c.pdf"],
        &["bjc", "--report", "a.bjc", "b.pdf", "--limit", "soon"],
    ] {
        assert_eq!(from_arguments(&words(wrong)), USAGE);
    }
}

#[test]
fn the_exit_code_follows_the_verdict() {
    let folder = folder("verdict");
    let (code, output) = run(&folder, Joint::example(), "good.pdf");
    assert_eq!(code, FULFILLED);
    let bytes = std::fs::read(output).expect("report");
    assert!(bytes.starts_with(b"%PDF"));
    let mut weak = Joint::example();
    for load in &mut weak.loads {
        load.force = load.force.map(|part| 20.0 * part);
    }
    let (code, output) = run(&folder, weak, "weak.csv");
    assert_eq!(code, NOT_FULFILLED);
    assert!(output.exists());
    let mut empty = Joint::example();
    empty.patterns.clear();
    let (code, output) = run(&folder, empty, "empty.pdf");
    assert_eq!(code, NO_REPORT);
    assert!(!output.exists());
    std::fs::remove_dir_all(folder).expect("cleaned");
}
