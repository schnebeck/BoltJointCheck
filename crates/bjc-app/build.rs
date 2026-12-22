// BoltJointCheck - crates/bjc-app/build.rs
// Hands commit, date, icon and version of the build to the program.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `BJC_BUILD` holds the short commit and its date as YYYY-MM-DD,
//! separated by a space; `./dev` sets it from git. Without it the program
//! shows its version alone.

include!("../../packaging/windows_resource.rs");

fn main() {
    println!("cargo:rerun-if-env-changed=BJC_BUILD");
    let build = std::env::var("BJC_BUILD").unwrap_or_default();
    println!("cargo:rustc-env=BJC_BUILD={build}");
    link_windows_resource(
        "boltjointcheck",
        "assets/boltjointcheck.ico",
        "Verification of multi-bolt joints",
    );
}
