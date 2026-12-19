// BoltJointCheck - crates/bjc-setup/src/setup/registry.rs
// File type and uninstall entry in the registry of the current user.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Everything lies below HKEY_CURRENT_USER: `Software\Classes` assigns the
//! extensions .bjc and .mcalc to the file type of BoltJointCheck and opens
//! them with the program; the entry below `Uninstall` lists BoltJointCheck under Settings > Apps.

use std::io::{self, ErrorKind};

use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

use super::places::Places;
use super::texts;
use super::UNINSTALL_FLAG;

const EXTENSIONS: [&str; 2] = [r"Software\Classes\.bjc", r"Software\Classes\.mcalc"];
const FILE_TYPE: &str = "BoltJointCheck.Projekt";
const CLASSES: &str = r"Software\Classes";
const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\BoltJointCheck";
const PUBLISHER: &str = "Thorsten Schnebeck";

fn file_type_key() -> String {
    format!(r"{CLASSES}\{FILE_TYPE}")
}

fn set_default(user: &RegKey, path: &str, value: &str) -> io::Result<()> {
    let (key, _) = user.create_subkey(path)?;
    key.set_value("", &value.to_string())
}

/// Writes the file type and the uninstall entry.
pub fn register(places: &Places) -> io::Result<()> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let program = places.program.display().to_string();
    let file_type = file_type_key();
    for extension in EXTENSIONS {
        set_default(&user, extension, FILE_TYPE)?;
    }
    set_default(&user, &file_type, texts::file_type_name())?;
    let icon = format!("\"{program}\",0");
    set_default(&user, &format!(r"{file_type}\DefaultIcon"), &icon)?;
    let open = format!("\"{program}\" \"%1\"");
    set_default(&user, &format!(r"{file_type}\shell\open\command"), &open)?;
    let (entry, _) = user.create_subkey(UNINSTALL)?;
    entry.set_value("DisplayName", &"BoltJointCheck".to_string())?;
    entry.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION").to_string())?;
    entry.set_value("Publisher", &PUBLISHER.to_string())?;
    entry.set_value("DisplayIcon", &program)?;
    entry.set_value("InstallLocation", &places.folder.display().to_string())?;
    let uninstall = format!("\"{}\" {UNINSTALL_FLAG}", places.setup.display());
    entry.set_value("UninstallString", &uninstall)?;
    entry.set_value("NoModify", &1u32)?;
    entry.set_value("NoRepair", &1u32)?;
    Ok(())
}

/// Deletes a key with its subkeys; a missing key is no error.
pub fn delete(user: &RegKey, path: &str) -> io::Result<()> {
    match user.delete_subkey_all(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Deletes an extension unless another program has taken it over.
fn release(user: &RegKey, extension: &str) -> io::Result<()> {
    let key = user.open_subkey(extension).ok();
    let assigned: Option<String> = key.and_then(|key| key.get_value("").ok());
    if assigned.as_deref() == Some(FILE_TYPE) {
        delete(user, extension)?;
    }
    Ok(())
}

/// Removes the file type and the uninstall entry. The extensions keep an
/// assignment that another program has made.
pub fn unregister() -> io::Result<()> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    for extension in EXTENSIONS {
        release(&user, extension)?;
    }
    delete(&user, &file_type_key())?;
    delete(&user, UNINSTALL)
}
