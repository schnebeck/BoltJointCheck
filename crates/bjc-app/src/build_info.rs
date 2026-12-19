// BoltJointCheck - crates/bjc-app/src/build_info.rs
// Version of the program with the commit it is built from.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The build script passes the commit and its date; see `build.rs`.

use crate::i18n::fill;

/// Version, commit and commit date of this program.
pub fn version() -> String {
    label(env!("CARGO_PKG_VERSION"), env!("BJC_BUILD"))
}

/// The version with the commit and the date from `build`, "commit
/// YYYY-MM-DD"; the version alone when `build` does not hold both.
pub fn label(version: &str, build: &str) -> String {
    let mut parts = build.split_whitespace();
    let (Some(commit), Some(date)) = (parts.next(), parts.next()) else {
        return version.to_string();
    };
    fill("about.build", &[version, commit, &local_date(date)])
}

/// The date YYYY-MM-DD in the order of the texts; unchanged when it has
/// another form.
fn local_date(date: &str) -> String {
    let parts: Vec<&str> = date.split('-').collect();
    match parts.as_slice() {
        [year, month, day] => fill("about.build_date", &[year, month, day]),
        _ => date.to_string(),
    }
}
