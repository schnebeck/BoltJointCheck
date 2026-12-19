// BoltJointCheck - crates/bjc-app/src/predecessor.rs
// Takes the settings of MCalc over at the first start.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The versions 1.x carry the name MCalc and keep their settings in a data
//! folder of that name. A start without settings of its own copies that
//! file; the original stays, so MCalc keeps working beside this program.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::APP_ID;

/// Application id of MCalc, the name of its data folder.
const MCALC_ID: &str = "mcalc";

/// Key of the settings that MCalc writes into the storage of eframe.
pub const MCALC_KEY: &str = "mcalc_preferences";

/// The file of eframe in the data folder of a program, `app.ron`.
fn settings_in(folder: &Path) -> PathBuf {
    folder.join("app").with_extension("ron")
}

/// Copies the settings file from the folder `from` into the folder `to`
/// unless one lies there. True when a file was copied.
pub fn copy_settings(from: &Path, to: &Path) -> io::Result<bool> {
    let source = settings_in(from);
    let target = settings_in(to);
    if target.exists() || !source.is_file() {
        return Ok(false);
    }
    fs::create_dir_all(to)?;
    fs::copy(source, target)?;
    Ok(true)
}

/// Takes the settings of MCalc over. Without them the program starts with
/// its defaults, so a failure stays silent.
pub fn take_over() {
    let folders = (eframe::storage_dir(MCALC_ID), eframe::storage_dir(APP_ID));
    if let (Some(from), Some(to)) = folders {
        let _ = copy_settings(&from, &to);
    }
}
