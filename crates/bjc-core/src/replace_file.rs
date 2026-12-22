// BoltJointCheck - crates/bjc-core/src/replace_file.rs
// Writes a file so that the one it replaces is never lost halfway.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bytes go into a new file in the same folder, which takes the name of
//! the old one once it is complete. A full disk or a crash leaves the old
//! file as it was. A link stays a link: the file that it names is replaced.
//! In a folder that takes no new file the old one is written in place.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Path of the new file beside `target`; the process id keeps two running
/// programs apart.
fn beside(target: &Path) -> PathBuf {
    let mut name = OsString::from(".");
    name.push(target.file_name().unwrap_or_default());
    name.push(format!(".{}.tmp", std::process::id()));
    target.with_file_name(name)
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// Replaces the file at `path` by one with these bytes, or creates it.
pub fn replace_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let old = fs::metadata(&target).ok();
    if old.as_ref().is_some_and(|old| old.permissions().readonly()) {
        return Err(ErrorKind::PermissionDenied.into());
    }
    let new = beside(&target);
    let written = write_new(&new, bytes).and_then(|()| {
        if let Some(old) = &old {
            fs::set_permissions(&new, old.permissions())?;
        }
        fs::rename(&new, &target)
    });
    let Err(error) = written else {
        return Ok(());
    };
    let _ = fs::remove_file(&new);
    match error.kind() {
        ErrorKind::PermissionDenied => fs::write(&target, bytes),
        _ => Err(error),
    }
}
