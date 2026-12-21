// BoltJointCheck - crates/bjc-app/tests/issue_groups.rs
// Findings that differ in their element alone are told once.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::issue_groups::grouped;
use bjc_core::validate::{Issue, IssueKind};

fn thin(body: &str, thickness: f64) -> Issue {
    Issue {
        kind: IssueKind::FemThinBody,
        subject: body.to_string(),
        other: String::new(),
        values: [thickness, 6.0],
    }
}

#[test]
fn alike_findings_name_every_element_once() {
    let issues = [
        thin("R1", 3.0),
        thin("R2", 3.0),
        thin("R3", 4.0),
        thin("R4", 3.0),
    ];
    let groups = grouped(&issues);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].others, ["R2", "R4"]);
    assert!(groups[1].others.is_empty());
    let text = groups[0].text();
    assert!(text.contains("R1") && text.ends_with("R2, R4."), "{text}");
    assert!(!groups[1].text().contains("R1"));
}
