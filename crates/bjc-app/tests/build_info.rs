// BoltJointCheck - crates/bjc-app/tests/build_info.rs
// The version names the commit and its date when the build knows them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::build_info::{label, version};

#[test]
fn the_version_carries_commit_and_date() {
    assert_eq!(
        label("0.2.0", "93321d2 2026-12-15"),
        "0.2.0 (93321d2 vom 15.12.2026)"
    );
    assert_eq!(
        label("0.2.0", "93321d2+ 2026-12-15"),
        "0.2.0 (93321d2+ vom 15.12.2026)"
    );
}

#[test]
fn without_a_commit_the_version_stands_alone() {
    assert_eq!(label("0.2.0", ""), "0.2.0");
    assert!(version().starts_with(env!("CARGO_PKG_VERSION")));
}
