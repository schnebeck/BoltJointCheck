// BoltJointCheck - crates/bjc-app/tests/checksum.rs
// The checksum follows the input and nothing else.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::checksum::of;
use bjc_app::samples;
use bjc_core::project::Project;

fn project() -> Project {
    samples::ALL[0].project().expect("sample")
}

#[test]
fn saving_and_loading_keeps_the_checksum() {
    for sample in samples::ALL {
        let first = sample.project().expect("sample");
        let text = first.to_text().expect("text");
        let second = Project::from_text(&text).expect("project");
        assert_eq!(of(&first), of(&second));
    }
}

#[test]
fn names_on_the_report_leave_the_checksum() {
    let plain = project();
    let mut named = plain.clone();
    named.document.project = "Crane".to_string();
    assert_eq!(of(&plain), of(&named));
}

#[test]
fn a_changed_load_changes_the_checksum() {
    let plain = project();
    let mut changed = plain.clone();
    changed.joint.loads[0].force[1] += 1.0;
    let digits = of(&plain).expect("checksum");
    assert_eq!(digits.len(), 19, "{digits}");
    assert_ne!(Some(digits), of(&changed));
}
