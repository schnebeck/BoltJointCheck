// BoltJointCheck - crates/bjc-setup/src/setup/mod.rs
// Installs or removes BoltJointCheck for the current user.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Started plainly, the installer installs; started with [`UNINSTALL_FLAG`],
//! as the entry under Settings > Apps does, it removes. Every step that
//! fails ends with a dialog that names the file and the reason.

mod ask;
mod install;
mod places;
mod predecessor;
mod registry;
mod texts;
mod uninstall;

/// Command line flag of the uninstaller.
pub const UNINSTALL_FLAG: &str = "--uninstall";

/// Runs the installer or the uninstaller and returns the exit status.
pub fn run() -> i32 {
    texts::choose_language();
    let uninstalling = std::env::args_os().any(|argument| argument == UNINSTALL_FLAG);
    let outcome = if uninstalling {
        uninstall::run()
    } else {
        install::run()
    };
    match outcome {
        Ok(()) => 0,
        Err(text) => {
            ask::fail(&text);
            1
        }
    }
}
