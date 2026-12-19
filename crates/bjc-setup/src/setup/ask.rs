// BoltJointCheck - crates/bjc-setup/src/setup/ask.rs
// Dialogs of the installer.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

use super::texts;

fn dialog(text: &str, level: MessageLevel, buttons: MessageButtons) -> MessageDialogResult {
    MessageDialog::new()
        .set_title(texts::title())
        .set_description(text)
        .set_level(level)
        .set_buttons(buttons)
        .show()
}

/// Asks a yes or no question; true for yes.
pub fn confirm(text: &str) -> bool {
    let answer = dialog(text, MessageLevel::Info, MessageButtons::YesNo);
    matches!(answer, MessageDialogResult::Yes)
}

/// Shows a message with an OK button.
pub fn inform(text: &str) {
    dialog(text, MessageLevel::Info, MessageButtons::Ok);
}

/// Shows an error with an OK button.
pub fn fail(text: &str) {
    dialog(text, MessageLevel::Error, MessageButtons::Ok);
}
