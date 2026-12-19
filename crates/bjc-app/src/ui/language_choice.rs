// BoltJointCheck - crates/bjc-app/src/ui/language_choice.rs
// Choice of the language of the user interface.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The list offers the language of the system and every language of the
//! folder `locales`, each named in its own words. The choice takes effect
//! in the next frame and is kept for the next start. The notice in the
//! status line goes with the switch.

use eframe::egui::{ComboBox, Context, Ui, ViewportCommand};

use crate::i18n::{self, fill, tr};
use crate::session::Session;

/// Width of the list, in points.
const WIDTH: f32 = 220.0;

/// Makes the chosen language current and names the window in it.
pub fn apply(context: &Context, chosen: Option<&str>) {
    let code = chosen
        .and_then(i18n::known)
        .unwrap_or_else(|| i18n::choose(None));
    i18n::set(code);
    context.send_viewport_cmd(ViewportCommand::Title(tr("app.title").to_string()));
}

/// Text of an entry: the system's language with its name, or a language.
fn entry(choice: Option<&str>) -> String {
    match choice {
        Some(code) => i18n::name(code).to_string(),
        None => fill(
            "settings.language_system",
            &[i18n::name(i18n::choose(None))],
        ),
    }
}

/// The list of languages in the settings window.
pub fn show(ui: &mut Ui, session: &mut Session) {
    let before = session.language.clone();
    ui.horizontal(|ui| {
        ui.label(tr("settings.language"));
        ComboBox::from_id_salt("language")
            .width(WIDTH)
            .selected_text(entry(session.language.as_deref()))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut session.language, None, entry(None));
                for code in i18n::codes() {
                    let choice = Some(code.to_string());
                    ui.selectable_value(&mut session.language, choice, entry(Some(code)));
                }
            });
    });
    ui.weak(tr("settings.language_hint"));
    if session.language != before {
        apply(ui.ctx(), session.language.as_deref());
        // A notice is a finished sentence about an earlier action; it would
        // stay in the language it was written in.
        session.notice = None;
    }
}
