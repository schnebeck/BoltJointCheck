// BoltJointCheck - crates/bjc-app/src/app.rs
// Main window: command bar, input panel, joint views, result panel.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;
use std::time::Duration;

use bjc_core::document::Document;
use bjc_core::model::Joint;
use eframe::egui::{self, Button, Key, KeyboardShortcut, Modifiers, Ui};

use crate::bolt_loads;
use crate::i18n::tr;
use crate::opening::own_program;
use crate::preferences::Preferences;
use crate::session::Session;
use crate::ui::{
    dialogs, file_drop, files, inputs, queue_window, results, series_window, status,
    unsaved_dialog, views,
};

const INPUT_WIDTH: f32 = 860.0;
/// Interval at which the window looks for the answer of a running calculation.
const POLL_INTERVAL: Duration = Duration::from_millis(250);
const RESULT_HEIGHT: f32 = 430.0;
/// Largest shares of the window that input and results take, so that the
/// view stays in sight in a small window.
const INPUT_SHARE: f32 = 0.6;
const RESULT_SHARE: f32 = 0.5;
/// Least width of the input and height left to the view, in points.
const LEAST_PANEL: f32 = 420.0;
const LEAST_VIEW: f32 = 200.0;
/// Height that the view with its switches and the button get at first, and
/// the least height of the results at first, in points.
const FIRST_VIEW: f32 = 330.0;
const FIRST_RESULTS: f32 = 200.0;
/// Space below the last line of the input and result panels, in points.
const PANEL_BOTTOM_MARGIN: i8 = 12;
const UNDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);
const REDO: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Y);
const REDO_SHIFTED: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);

/// Buttons and keys that take changes of the input back and repeat them.
/// While a text field has the keyboard, the keys belong to its own text.
fn history_keys(ui: &mut Ui, session: &mut Session) {
    let typing = ui.ctx().text_edit_focused();
    let pressed = |ui: &mut Ui, shortcut: &KeyboardShortcut| {
        !typing && ui.input_mut(|input| input.consume_shortcut(shortcut))
    };
    // The shifted key comes first: it also matches the plain undo key.
    let redo_key = pressed(ui, &REDO_SHIFTED) || pressed(ui, &REDO);
    let undo_key = pressed(ui, &UNDO);
    if undo_key {
        session.undo();
    } else if redo_key {
        session.redo();
    }
}

/// Edit menu: undo, redo and clearing the whole input.
fn edit_menu(ui: &mut Ui, session: &mut Session) {
    ui.menu_button(tr("menu.edit"), |ui| {
        let undo = ui
            .add_enabled(session.can_undo(), Button::new(tr("app.undo")))
            .on_hover_text(tr("app.undo_hint"));
        let redo = ui
            .add_enabled(session.can_redo(), Button::new(tr("app.redo")))
            .on_hover_text(tr("app.redo_hint"));
        ui.separator();
        let clear = ui
            .button(tr("app.clear"))
            .on_hover_text(tr("app.clear_hint"));
        if undo.clicked() {
            session.undo();
        } else if redo.clicked() {
            session.redo();
        } else if clear.clicked() {
            session.joint = Joint::default();
            session.document = Document::default();
        }
        if undo.clicked() || redo.clicked() || clear.clicked() {
            ui.close();
        }
    });
}

#[derive(Default)]
pub struct BjcApp {
    session: Session,
}

impl BjcApp {
    /// The window with the project file named at start, if any. A file that
    /// cannot be opened leaves the empty input and its error in the command bar.
    /// The kept settings choose the methods and shown loads, and without a
    /// file the parametrization of the solver.
    pub fn new(file: Option<&Path>, kept: Option<Preferences>) -> Self {
        let mut session = Session::default();
        if let Some(kept) = &kept {
            kept.apply(&mut session, file.is_none());
        }
        if let Some(path) = file {
            files::open_path(&mut session, path);
        }
        session.acceleration.apply();
        crate::acceleration::Acceleration::search();
        // The kept settings are no change of the input and no step to undo.
        session.begin();
        Self { session }
    }
}

fn command_bar(ui: &mut Ui, session: &mut Session) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        history_keys(ui, session);
        files::keys(ui, session);
        dialogs::file_menu(ui, session);
        edit_menu(ui, session);
        ui.separator();
        dialogs::program_buttons(ui);
    });
    ui.add_space(4.0);
}

/// True while one edit is under way: a pointer button is down, or the text
/// field that had the keyboard in the frame before still has it. A drag and
/// the typing into one field thus become one step each.
fn editing(ui: &Ui) -> bool {
    let slot = egui::Id::unique("edited_field");
    let typing = ui.ctx().text_edit_focused();
    let field = ui.memory(|memory| memory.focused()).filter(|_| typing);
    let previous: Option<Option<egui::Id>> = ui.data(|data| data.get_temp(slot));
    ui.data_mut(|data| data.insert_temp(slot, field));
    let same_field = field.is_some() && previous == Some(field);
    same_field || ui.input(|input| input.pointer.any_down())
}

/// Frame of the input and result panels: the usual panel frame with room
/// below the last line, so scrolled content does not end at the window edge.
fn panel_frame(ui: &Ui) -> egui::Frame {
    let mut frame = egui::Frame::side_top_panel(ui.style());
    frame.inner_margin.bottom = PANEL_BOTTOM_MARGIN;
    frame
}

/// Draws the whole window content into `ui`.
pub fn draw(ui: &mut Ui, session: &mut Session) {
    unsaved_dialog::guard_close(ui.ctx(), session);
    file_drop::handle(ui.ctx(), session);
    egui::Panel::top("commands").show(ui, |ui| command_bar(ui, session));
    egui::Panel::bottom("status").show(ui, |ui| status::line(ui, session));
    let widest = INPUT_SHARE * ui.available_width();
    egui::Panel::left("inputs")
        .resizable(true)
        .default_size(INPUT_WIDTH.min(widest))
        .max_size(widest.max(LEAST_PANEL))
        .frame(panel_frame(ui))
        .show(ui, |ui| inputs::show(ui, session));
    // Edits of this frame withdraw the confirmation before the results are shown.
    // The command bar is already drawn and shows the change in the next frame.
    if session.sync() | session.poll() {
        ui.ctx().request_repaint();
    }
    let queue_changed = session.queue.poll(own_program());
    if session.computes() || session.speed.poll() || queue_changed || session.queue.is_running() {
        ui.ctx().request_repaint_after(POLL_INTERVAL);
    }
    let height = ui.available_height();
    let left = (height - FIRST_VIEW).max(FIRST_RESULTS);
    let highest = left.min(RESULT_SHARE * height);
    egui::Panel::bottom("results")
        .resizable(true)
        .default_size(RESULT_HEIGHT.min(highest))
        .max_size(ui.available_height() - LEAST_VIEW)
        .frame(panel_frame(ui))
        .show(ui, |ui| results::show(ui, session));
    // The button has a panel of its own: it stays in sight at any size.
    egui::Panel::bottom("action")
        .resizable(false)
        .show_separator_line(false)
        .show(ui, |ui| status::action(ui, session));
    let bolt_loads = bolt_loads::of(session);
    let confirmed = session.is_confirmed() && session.fem.enabled;
    egui::CentralPanel::default().show(ui, |ui| {
        let model = views::Model {
            joint: &session.joint,
            bolt_loads,
            held: session.fem.enabled,
            surface: session
                .fem
                .analysis()
                .filter(|_| confirmed)
                .map(|analysis| &analysis.surface),
        };
        views::show(
            ui,
            &model,
            &mut session.camera,
            &mut session.navigation,
            &mut session.shown,
        );
    });
    dialogs::show(ui, session);
    queue_window::show(ui, session);
    series_window::show(ui, session);
    unsaved_dialog::show(ui.ctx(), session);
    session.settle(editing(ui));
}

impl eframe::App for BjcApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        draw(ui, &mut self.session);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        Preferences::of(&self.session).store(storage);
    }
}
