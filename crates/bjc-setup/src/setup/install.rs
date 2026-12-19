// BoltJointCheck - crates/bjc-setup/src/setup/install.rs
// Installation of BoltJointCheck for the current user.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Steps: program file, installer copy as uninstaller, samples, start menu
//! entry, registry. A second run replaces an installation in place, and an
//! installed MCalc is removed.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use super::places::{self, Places};
use super::{ask, predecessor, registry, texts};

/// The program file built into the installer; empty when it lies beside it.
static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));

/// Flag of boltjointcheck.exe that writes the samples into their folder and prints it.
const WRITE_EXAMPLES: &str = "--write-examples";

pub fn run() -> Result<(), String> {
    let places = places::find()?;
    if !ask::confirm(&texts::install_question(&places.folder)) {
        return Ok(());
    }
    fs::create_dir_all(&places.folder)
        .map_err(|error| texts::not_written(&places.folder, &error))?;
    write_program(&places.program)?;
    copy_installer(&places.setup)?;
    let examples = write_examples(&places.program)?;
    shortcut(&places)?;
    registry::register(&places).map_err(|error| texts::registry_failed(&error))?;
    predecessor::remove()?;
    ask::inform(&texts::installed(&places.folder, &examples));
    Ok(())
}

/// Writes boltjointcheck.exe from the payload or copies the one beside the installer.
fn write_program(target: &Path) -> Result<(), String> {
    let written = if PAYLOAD.is_empty() {
        let beside = beside_installer(places::PROGRAM)?;
        fs::copy(beside, target).map(|_| ())
    } else {
        fs::write(target, PAYLOAD)
    };
    written.map_err(|error| match error.kind() {
        ErrorKind::PermissionDenied => texts::program_running().to_string(),
        _ => texts::not_written(target, &error),
    })
}

fn beside_installer(name: &str) -> Result<std::path::PathBuf, String> {
    let installer = std::env::current_exe().map_err(|error| texts::not_found(name, &error))?;
    let folder = installer.parent().ok_or(texts::no_user_folder())?;
    Ok(folder.join(name))
}

/// Keeps a copy of the installer in the program folder for the uninstall
/// entry, unless it runs from there.
fn copy_installer(target: &Path) -> Result<(), String> {
    let installer =
        std::env::current_exe().map_err(|error| texts::not_found(places::SETUP, &error))?;
    let same = match (fs::canonicalize(&installer), fs::canonicalize(target)) {
        (Ok(running), Ok(kept)) => running == kept,
        _ => false,
    };
    if same {
        return Ok(());
    }
    fs::copy(&installer, target)
        .map(|_| ())
        .map_err(|error| texts::not_written(target, &error))
}

/// Lets the program write its samples and returns the folder it names.
fn write_examples(program: &Path) -> Result<String, String> {
    let output = Command::new(program)
        .arg(WRITE_EXAMPLES)
        .output()
        .map_err(|error| texts::examples_failed(&error.to_string()))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr);
        return Err(texts::examples_failed(detail.trim()));
    }
    let folder = String::from_utf8_lossy(&output.stdout);
    Ok(folder.trim().to_string())
}

fn shortcut(places: &Places) -> Result<(), String> {
    if let Some(menu) = places.link.parent() {
        fs::create_dir_all(menu).map_err(|error| texts::not_written(menu, &error))?;
    }
    let mut link = mslnk::ShellLink::new(&places.program)
        .map_err(|error| texts::link_failed(&format!("{error:?}")))?;
    link.set_working_dir(Some(places.folder.display().to_string()));
    link.create_lnk(&places.link)
        .map_err(|error| texts::link_failed(&format!("{error:?}")))
}
