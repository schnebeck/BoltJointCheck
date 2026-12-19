// BoltJointCheck - crates/bjc-setup/src/setup/predecessor.rs
// Removes an installed MCalc.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The versions 1.x are installed under the name MCalc. This program opens
//! their project files and takes their settings over, so the installer
//! removes their program files, start menu entry, file type and uninstall
//! entry. The settings and the folder in the documents stay.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

use super::{places, registry, texts};

const NAME: &str = "MCalc";
const PROGRAM: &str = "mcalc.exe";
const SETUP: &str = "mcalc-setup.exe";
const KEYS: [&str; 2] = [
    r"Software\Classes\MCalc.Projekt",
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\MCalc",
];

/// Deletes a file; a missing one is no error.
fn delete_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Removes MCalc. Its folder goes only when nothing else lies in it.
pub fn remove() -> Result<(), String> {
    let old = places::named(NAME, PROGRAM, SETUP)?;
    for file in [&old.program, &old.setup, &old.link] {
        delete_file(file).map_err(|error| match error.kind() {
            ErrorKind::PermissionDenied => texts::mcalc_running().to_string(),
            _ => texts::not_removed(file, &error),
        })?;
    }
    let _ = fs::remove_dir(&old.folder);
    let user = RegKey::predef(HKEY_CURRENT_USER);
    for key in KEYS {
        registry::delete(&user, key).map_err(|error| texts::registry_failed(&error))?;
    }
    Ok(())
}
