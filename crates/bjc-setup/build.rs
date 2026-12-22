// BoltJointCheck - crates/bjc-setup/build.rs
// Embeds the program file named in BJC_SETUP_PAYLOAD into the installer.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! With BJC_SETUP_PAYLOAD the installer carries that boltjointcheck.exe in itself
//! and is one file. Without it the payload is empty, and the installer
//! copies the boltjointcheck.exe that lies beside it.

use std::env;
use std::fs;
use std::path::PathBuf;

const PAYLOAD_VARIABLE: &str = "BJC_SETUP_PAYLOAD";

include!("../../packaging/windows_resource.rs");

fn main() {
    link_windows_resource(
        "boltjointcheck-setup",
        "../bjc-app/assets/boltjointcheck.ico",
        "Installer of BoltJointCheck",
    );
    println!("cargo:rerun-if-env-changed={PAYLOAD_VARIABLE}");
    let out_dir = env::var_os("OUT_DIR").expect("cargo sets OUT_DIR");
    let target = PathBuf::from(out_dir).join("payload.bin");
    match env::var_os(PAYLOAD_VARIABLE) {
        Some(source) => {
            let source = PathBuf::from(source);
            println!("cargo:rerun-if-changed={}", source.display());
            fs::copy(&source, &target).expect("program file to embed");
        }
        None => fs::write(&target, []).expect("empty payload"),
    }
}
