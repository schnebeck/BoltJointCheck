// BoltJointCheck - crates/bjc-setup/src/setup/texts.rs
// Texts of the installer dialogs, in the language of the system.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The words stand in the section `[setup]` of the localization files of
//! the program; [`choose_language`] picks the one of the system.

use std::io;
use std::path::Path;

use bjc_l10n::{fill, tr};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Makes the language of the system the one of the dialogs.
pub fn choose_language() {
    bjc_l10n::set(bjc_l10n::choose(None));
}

pub fn title() -> &'static str {
    tr("setup.title")
}

pub fn file_type_name() -> &'static str {
    tr("setup.file_type")
}

pub fn no_user_folder() -> &'static str {
    tr("setup.no_user_folder")
}

pub fn program_running() -> &'static str {
    tr("setup.program_running")
}

pub fn mcalc_running() -> &'static str {
    tr("setup.mcalc_running")
}

pub fn uninstall_question() -> &'static str {
    tr("setup.uninstall_question")
}

pub fn uninstalled() -> &'static str {
    tr("setup.uninstalled")
}

pub fn install_question(folder: &Path) -> String {
    let folder = folder.display().to_string();
    fill("setup.install_question", &[VERSION, &folder])
}

pub fn installed(folder: &Path, examples: &str) -> String {
    let folder = folder.display().to_string();
    fill("setup.installed", &[VERSION, &folder, examples])
}

pub fn not_written(path: &Path, error: &io::Error) -> String {
    let path = path.display().to_string();
    fill("setup.not_written", &[&path, &error.to_string()])
}

pub fn not_removed(path: &Path, error: &io::Error) -> String {
    let path = path.display().to_string();
    fill("setup.not_removed", &[&path, &error.to_string()])
}

pub fn not_found(name: &str, error: &io::Error) -> String {
    fill("setup.not_found", &[name, &error.to_string()])
}

pub fn examples_failed(detail: &str) -> String {
    fill("setup.examples_failed", &[detail])
}

pub fn link_failed(detail: &str) -> String {
    fill("setup.link_failed", &[detail])
}

pub fn registry_failed(error: &io::Error) -> String {
    fill("setup.registry_failed", &[&error.to_string()])
}
