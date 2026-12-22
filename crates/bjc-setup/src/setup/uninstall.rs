// BoltJointCheck - crates/bjc-setup/src/setup/uninstall.rs
// Removal of BoltJointCheck for the current user.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The uninstaller is the copy of the installer in the program folder, so
//! it cannot delete its own file while it runs. After the last dialog it
//! hands that file to a hidden command shell that waits two seconds, until
//! the uninstaller has ended, and then deletes it, and the folder if nothing
//! else lies in it. The samples and the user's project files stay, wherever
//! they lie.

use std::fs;
use std::io::ErrorKind;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use super::places;
use super::{ask, registry, texts};

/// Process creation flag of Windows: no console window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn run() -> Result<(), String> {
    let places = places::find()?;
    if !ask::confirm(texts::uninstall_question()) {
        return Ok(());
    }
    match fs::remove_file(&places.program) {
        Err(error) if error.kind() == ErrorKind::PermissionDenied => {
            return Err(texts::program_running().to_string());
        }
        Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(texts::not_removed(&places.program, &error));
        }
        _ => {}
    }
    match fs::remove_file(&places.link) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(texts::not_removed(&places.link, &error));
        }
        _ => {}
    }
    registry::unregister().map_err(|error| texts::registry_failed(&error))?;
    ask::inform(texts::uninstalled());
    remove_later(&places.setup, &places.folder);
    Ok(())
}

/// Deletes `program` and the empty `folder` with a hidden command shell
/// once this program has ended. What is left behind does no harm, so a
/// failure stays silent.
fn remove_later(program: &Path, folder: &Path) {
    let command = format!(
        "/C ping -n 3 127.0.0.1 >NUL & del /F /Q \"{}\" & rmdir \"{}\"",
        program.display(),
        folder.display()
    );
    let _ = Command::new("cmd")
        .raw_arg(command)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}
