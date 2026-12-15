// MCalc - crates/mcalc-app/build.rs
// Hands the commit and commit date of the build to the program.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `MCALC_BUILD` holds the short commit and its date as YYYY-MM-DD,
//! separated by a space; `./dev` sets it from git. Without it the program
//! shows its version alone.

fn main() {
    println!("cargo:rerun-if-env-changed=MCALC_BUILD");
    let build = std::env::var("MCALC_BUILD").unwrap_or_default();
    println!("cargo:rustc-env=MCALC_BUILD={build}");
}
