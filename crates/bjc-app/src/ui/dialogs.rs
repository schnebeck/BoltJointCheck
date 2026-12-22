// BoltJointCheck - crates/bjc-app/src/ui/dialogs.rs
// Program menu with the settings and the window about the program.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_fem::accel;
use eframe::egui::{self, Checkbox, Frame, Id, Pos2, Stroke, Ui, Vec2};

use crate::build_info;
use crate::i18n::{fill, tr};
use crate::session::Session;
use crate::ui::{files, hint, language_choice, list_choice, mesh_view, report_fields, speed_panel};

/// Where the open windows hang: below the button that opened them.
#[derive(Debug, Clone, Copy, Default)]
struct Open {
    settings: Option<Pos2>,
    about: Option<Pos2>,
}

/// Gap between a button and the window below it, in points.
const GAP: f32 = 4.0;

fn slot() -> Id {
    Id::unique("program_dialogs")
}

/// File menu: open, save, save as and the export of the report.
pub fn file_menu(ui: &mut Ui, session: &mut Session) {
    ui.menu_button(tr("menu.file"), |ui| files::entries(ui, session));
}

/// A click opens the window below the button, a second click closes it.
fn toggle(ui: &mut Ui, text: &'static str, place: &mut Option<Pos2>) {
    let button = ui.button(tr(text));
    if button.clicked() {
        let below = button.rect.left_bottom() + Vec2::new(0.0, GAP);
        *place = if place.is_some() { None } else { Some(below) };
    }
}

/// Buttons that open the settings and the window about the program.
pub fn program_buttons(ui: &mut Ui) {
    let mut open: Open = ui.data(|data| data.get_temp(slot()).unwrap_or_default());
    toggle(ui, "menu.settings", &mut open.settings);
    toggle(ui, "menu.about", &mut open.about);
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

/// The switches of the solver and the test that finds the fastest ones.
fn performance(ui: &mut Ui, session: &mut Session) {
    let before = session.acceleration;
    let found = matches!(accel::known(), Some(Some(_)));
    let card = Checkbox::new(&mut session.acceleration.card, tr("settings.card"));
    ui.add_enabled(found, card);
    hint::text(ui, "settings.card_hint");
    ui.label(card_text());
    ui.add_space(8.0);
    ui.checkbox(&mut session.acceleration.single, tr("settings.single"));
    hint::text(ui, "settings.single_hint");
    if session.acceleration != before {
        session.acceleration.apply();
    }
    ui.separator();
    speed_panel::show(ui, session);
}

/// The settings that everybody uses come first; those of the solver are
/// folded until its speed test runs.
fn settings(ui: &mut Ui, session: &mut Session) {
    language_choice::show(ui, session);
    ui.separator();
    report_fields::author(ui, &mut session.author);
    ui.separator();
    mesh_view::scale_choice(ui, &mut session.shown.mesh.basis);
    ui.separator();
    let busy = session.speed.running();
    egui::CollapsingHeader::new(tr("settings.performance"))
        .id_salt("performance")
        .default_open(busy)
        .show(ui, |ui| performance(ui, session));
}

fn about(ui: &mut Ui) {
    ui.heading(tr("app.title"));
    ui.label(fill("about.version", &[&build_info::version()]));
    ui.label(tr("about.purpose"));
    ui.separator();
    let cores = num_cpus::get_physical();
    ui.label(fill("about.cores", &[&cores.to_string()]));
    ui.label(card_text());
    ui.separator();
    ui.label(tr("about.license"));
    ui.label(tr("about.source"));
}

/// Widest text of the windows, in points.
const WIDTH: f32 = 440.0;
/// Room that title, margins and shadow of a dialog take, in points.
const FRAME_HEIGHT: f32 = 64.0;
/// Least height of the contents, for a very low program window.
const LEAST_HEIGHT: f32 = 120.0;

/// Frame that sets a window off from the main window: a line in the
/// colour of selections and a deeper shadow.
pub(super) fn frame(ui: &Ui) -> Frame {
    let visuals = ui.visuals();
    let mut frame = Frame::window(ui.style()).stroke(Stroke::new(1.5, visuals.selection.bg_fill));
    frame.shadow.spread = 6;
    frame.shadow.blur = 24;
    frame
}

/// Shows a dialog below its button while `place` is set. What does not fit
/// between the button and the lower edge of the program window scrolls.
fn dialog(
    ui: &Ui,
    title: &'static str,
    place: &mut Option<Pos2>,
    add_contents: impl FnOnce(&mut Ui),
) {
    let Some(at) = *place else {
        return;
    };
    let room = ui.ctx().content_rect().bottom() - at.y - FRAME_HEIGHT;
    let mut shown = true;
    egui::Window::new(tr(title))
        .fixed_pos(at)
        .resizable(false)
        .collapsible(false)
        .frame(frame(ui))
        .open(&mut shown)
        .show(ui.ctx(), |ui| {
            list_choice::show_scroll_bar(ui);
            egui::ScrollArea::vertical()
                .max_height(room.max(LEAST_HEIGHT))
                .show(ui, |ui| {
                    ui.set_width(WIDTH);
                    add_contents(ui);
                });
        });
    if !shown {
        *place = None;
    }
}

/// Draws the open dialogs.
pub fn show(ui: &mut Ui, session: &mut Session) {
    let mut open: Open = ui.data(|data| data.get_temp(slot()).unwrap_or_default());
    dialog(ui, "settings.title", &mut open.settings, |ui| {
        settings(ui, session);
    });
    dialog(ui, "about.title", &mut open.about, about);
    ui.data_mut(|data| data.insert_temp(slot(), open));
}
