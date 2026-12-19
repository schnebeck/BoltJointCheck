// BoltJointCheck - crates/bjc-setup/src/setup/places.rs
// Folders and files of an installation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! BoltJointCheck lives in `%LOCALAPPDATA%\Programs\BoltJointCheck`, the place Windows
//! provides for programs of one user, and its start menu entry in the
//! user's start menu. Both need no administrator rights.

use std::path::PathBuf;

use super::texts;

/// File name of the program.
pub const PROGRAM: &str = "boltjointcheck.exe";

/// File name of the installer kept in the program folder as uninstaller.
pub const SETUP: &str = "boltjointcheck-setup.exe";

/// Name of the program folder and of the start menu entry.
const NAME: &str = "BoltJointCheck";

/// Start menu of the user below the roaming application data.
const START_MENU: [&str; 4] = ["Microsoft", "Windows", "Start Menu", "Programs"];

pub struct Places {
    pub folder: PathBuf,
    pub program: PathBuf,
    pub setup: PathBuf,
    pub link: PathBuf,
}

/// The places of the installation for the current user.
pub fn find() -> Result<Places, String> {
    named(NAME, PROGRAM, SETUP)
}

/// The places of a program with the given name and files.
pub fn named(name: &str, program: &str, setup: &str) -> Result<Places, String> {
    let local = dirs::data_local_dir().ok_or(texts::no_user_folder())?;
    let roaming = dirs::data_dir().ok_or(texts::no_user_folder())?;
    let folder = local.join("Programs").join(name);
    let mut link = roaming;
    for part in START_MENU {
        link.push(part);
    }
    link.push(format!("{name}.lnk"));
    Ok(Places {
        program: folder.join(program),
        setup: folder.join(setup),
        folder,
        link,
    })
}
