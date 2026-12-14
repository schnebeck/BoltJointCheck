// MCalc - crates/mcalc-app/src/ui/dialogs.rs
// Program menu with the settings and the window about the program.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Id, Ui};
use mcalc_fem::accel;

use crate::i18n::{fill, tr};
use crate::session::Session;
use crate::ui::files;

/// Which of the windows are open.
#[derive(Debug, Clone, Copy, Default)]
struct Open {
    settings: bool,
    about: bool,
}

fn slot() -> Id {
    Id::unique("program_dialogs")
}

/// File menu: open, save, save as and the export of the report.
pub fn file_menu(ui: &mut Ui, session: &mut Session) {
    ui.menu_button(tr("menu.file"), |ui| files::entries(ui, session));
}

/// Buttons that open the settings and the window about the program.
pub fn program_buttons(ui: &mut Ui) {
    let mut open: Open = ui.data(|data| data.get_temp(slot()).unwrap_or_default());
    if ui.button(tr("menu.settings")).clicked() {
        open.settings = true;
    }
    if ui.button(tr("menu.about")).clicked() {
        open.about = true;
    }
    ui.data_mut(|data| data.insert_temp(slot(), open));
}

/// The card as the search found it, in words.
pub fn card_text() -> String {
    match accel::known() {
        None => tr("status.searching").to_string(),
        Some(None) => tr("settings.card_none").to_string(),
        Some(Some(name)) => fill("settings.card_found", &[&name]),
    }
}

fn settings(ui: &mut Ui, session: &mut Session) {
    let before = session.acceleration;
    let wide = ui.available_width().min(460.0);
    ui.set_max_width(wide);
    ui.checkbox(&mut session.acceleration.card, tr("settings.card"));
    ui.weak(tr("settings.card_hint"));
    ui.label(card_text());
    ui.add_space(8.0);
    ui.checkbox(&mut session.acceleration.parallel, tr("settings.parallel"));
    ui.weak(tr("settings.parallel_hint"));
    if session.acceleration != before {
        session.acceleration.apply();
    }
}

fn about(ui: &mut Ui) {
    ui.heading(tr("app.title"));
    ui.label(fill("about.version", &[env!("CARGO_PKG_VERSION")]));
    ui.label(tr("about.purpose"));
    ui.separator();
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    ui.label(fill("about.threads", &[&threads.to_string()]));
    ui.label(card_text());
    ui.separator();
    ui.label(tr("about.license"));
    ui.label(tr("about.source"));
}

/// Draws the open windows.
pub fn show(ui: &mut Ui, session: &mut Session) {
    let mut open: Open = ui.data(|data| data.get_temp(slot()).unwrap_or_default());
    let context = ui.ctx().clone();
    egui::Window::new(tr("settings.title"))
        .open(&mut open.settings)
        .resizable(false)
        .collapsible(false)
        .show(&context, |ui| settings(ui, session));
    egui::Window::new(tr("about.title"))
        .open(&mut open.about)
        .resizable(false)
        .collapsible(false)
        .show(&context, about);
    ui.data_mut(|data| data.insert_temp(slot(), open));
}
