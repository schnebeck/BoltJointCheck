// BoltJointCheck - crates/bjc-app/src/ui/queue_window.rs
// Window of the projects that calculate one after the other.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The window stands beside the input, which stays in use while the queue
//! calculates. The table comes first, the choices for the run below it and
//! the actions at the lower edge.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::collapsing_header::CollapsingState;
use eframe::egui::{self, Button, Context, Id, Modal, Ui};

use super::{dialogs, hint, queue_choices, queue_files, queue_table, unsaved_dialog};
use crate::file_messages::shown;
use crate::i18n::{self, fill, tr};
use crate::opening::{own_program, show_outside};
use crate::queue::job::Settings;
use crate::queue::plan::PDF;
use crate::queue::words;
use crate::session::Session;
use crate::unsaved::Pending;

/// Size of the window when it opens for the first time, in points.
const FIRST_SIZE: egui::Vec2 = egui::vec2(1000.0, 560.0);
const LEAST_SIZE: egui::Vec2 = egui::vec2(640.0, 320.0);
/// Room that the parts below the table take, in points.
const LOWER_HEIGHT: f32 = 170.0;
const LEAST_TABLE: f32 = 90.0;
/// Widest text of the question before the program closes, in points.
const QUESTION_WIDTH: f32 = 420.0;
/// Interval at which the window looks for changed project files.
const LOOK_INTERVAL: Duration = Duration::from_secs(2);

/// State of the window; it does not belong to the queue.
#[derive(Debug, Clone, Default)]
pub struct QueueView {
    pub shown: bool,
    /// The project whose buttons are in use.
    pub chosen: Option<PathBuf>,
    /// The program is asked to close while the queue calculates.
    pub closing: bool,
    looked: Option<Instant>,
    /// A project was opened; the window makes room for it.
    folds: bool,
}

/// Looks for changed files when the window opens and at an interval after.
fn look(context: &Context, session: &mut Session) {
    let view = &mut session.queue_view;
    if view
        .looked
        .is_none_or(|last| last.elapsed() > LOOK_INTERVAL)
    {
        view.looked = Some(Instant::now());
        session.queue.refresh();
    }
    context.request_repaint_after(LOOK_INTERVAL);
}

/// The project in the line that was clicked last.
fn chosen(session: &Session) -> Option<usize> {
    let path = session.queue_view.chosen.as_ref()?;
    let entries = session.queue.entries();
    entries.iter().position(|entry| entry.listed.path == *path)
}

fn slot() -> Id {
    Id::unique("queue_window")
}

/// Folds the window down to its title, so that the opened project is in
/// sight; a click on the title line brings the table back.
fn fold(context: &Context) {
    let id = slot().with("collapsing");
    let mut state = CollapsingState::load_with_default_open(context, id, true);
    state.set_open(false);
    state.store(context);
}

/// Opens the project of the line with its kept result.
fn open(context: &Context, session: &mut Session, index: usize) {
    let entry = &session.queue.entries()[index];
    let pending = Pending::Kept {
        project: entry.listed.path.clone(),
        kept: entry.kept(&session.queue.folder()),
    };
    unsaved_dialog::request(context, session, pending);
    session.queue_view.folds = true;
}

fn additions(ui: &mut Ui, session: &mut Session) {
    ui.horizontal(|ui| {
        if ui.button(tr("queue.add_files")).clicked() {
            queue_files::add_to_queue(session);
        }
        let folder = ui.button(tr("queue.add_folder"));
        let folder = folder.on_hover_text(tr("queue.add_folder_hint"));
        if folder.clicked() {
            queue_files::add_folder_to_queue(session);
        }
        let index = chosen(session);
        let free = index.is_some() && !session.queue.is_running();
        let button = ui.add_enabled(free, Button::new(tr("queue.remove")));
        let button = button.on_hover_text(tr("queue.remove_hint"));
        let button = button.on_disabled_hover_text(tr("queue.remove_blocked"));
        if let (true, Some(index)) = (button.clicked(), index) {
            session.queue.remove(index);
        }
    });
}

/// Starts the open projects or stops the running one.
fn run_button(ui: &mut Ui, session: &mut Session) {
    if session.queue.is_running() {
        let button = ui.button(tr("queue.stop"));
        if button.on_hover_text(tr("queue.stop_hint")).clicked() {
            session.queue.stop();
        }
        return;
    }
    let open = session.queue.open().len();
    let text = match open == session.queue.entries().len() {
        true => tr("queue.start").to_string(),
        false => fill("queue.start_open", &[&open.to_string()]),
    };
    let button = ui.add_enabled(open > 0, Button::new(egui::RichText::new(text).strong()));
    let button = button.on_hover_text(tr("queue.start_hint"));
    let button = button.on_disabled_hover_text(tr("queue.start_blocked"));
    if button.clicked() {
        let settings = Settings {
            language: i18n::current().to_string(),
            author: session.author.clone(),
            acceleration: session.acceleration,
        };
        session.queue.start(own_program(), settings);
    }
}

fn actions(ui: &mut Ui, session: &mut Session) {
    ui.horizontal(|ui| {
        run_button(ui, session);
        ui.separator();
        let index = chosen(session);
        let button = ui.add_enabled(index.is_some(), Button::new(tr("queue.show")));
        let button = button.on_hover_text(tr("queue.show_hint"));
        let button = button.on_disabled_hover_text(tr("queue.choose_line"));
        if let (true, Some(index)) = (button.clicked(), index) {
            open(&ui.ctx().clone(), session, index);
        }
        let folder = session.queue.folder();
        let entry = index.map(|index| &session.queue.entries()[index]);
        let report = entry.and_then(|entry| entry.report(&folder, PDF));
        let button = ui.add_enabled(report.is_some(), Button::new(tr("queue.show_pdf")));
        let button = button.on_disabled_hover_text(tr("queue.show_pdf_blocked"));
        if let (true, Some(path)) = (button.clicked(), report) {
            if let Err(error) = show_outside(&path) {
                session.queue.message = Some(format!("{}: {error}", shown(&path)));
            }
        }
        let filled = !session.queue.entries().is_empty();
        let button = ui.add_enabled(filled, Button::new(tr("queue.export")));
        if button.on_hover_text(tr("queue.export_hint")).clicked() {
            queue_files::export_queue(session);
        }
    });
}

fn contents(ui: &mut Ui, session: &mut Session) {
    hint::text(ui, "queue.hint");
    additions(ui, session);
    ui.separator();
    let height = (ui.available_height() - LOWER_HEIGHT).max(LEAST_TABLE);
    let mut opened = None;
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .max_height(height)
        .show(ui, |ui| {
            opened = queue_table::show(ui, &session.queue, &mut session.queue_view.chosen);
        });
    if let Some(index) = opened {
        open(&ui.ctx().clone(), session, index);
    }
    ui.separator();
    if !session.queue.entries().is_empty() {
        ui.strong(words::summary(&session.queue));
    }
    queue_choices::show(ui, &mut session.queue);
    if let Some(message) = &session.queue.message {
        ui.colored_label(ui.visuals().warn_fg_color, message);
    }
    ui.add_space(4.0);
    actions(ui, session);
}

/// Asks before the program closes while the queue calculates.
fn question(context: &Context, session: &mut Session) {
    if !session.queue_view.closing {
        return;
    }
    let [mut end, mut go_on] = [false, !session.queue.is_running()];
    let modal = Modal::new(Id::unique("queue_closing")).show(context, |ui| {
        ui.set_max_width(QUESTION_WIDTH);
        ui.heading(tr("queue.closing_title"));
        ui.label(tr("queue.closing"));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            go_on |= ui.button(tr("queue.closing_stay")).clicked();
            end = ui.button(tr("queue.closing_end")).clicked();
        });
    });
    if end {
        session.queue.stop();
        session.queue_view.closing = false;
        unsaved_dialog::request(context, session, Pending::Close);
    } else if go_on || modal.should_close() {
        session.queue_view.closing = false;
    }
}

/// Draws the window while it is open, and the question before closing.
pub fn show(ui: &mut Ui, session: &mut Session) {
    let context = ui.ctx().clone();
    question(&context, session);
    if !session.queue_view.shown {
        session.queue_view.looked = None;
        return;
    }
    look(&context, session);
    let room = context.content_rect().size() - egui::vec2(40.0, 60.0);
    let mut shown = true;
    egui::Window::new(tr("queue.title"))
        .id(slot())
        .default_size(FIRST_SIZE.min(room))
        .min_size(LEAST_SIZE.min(room))
        .max_size(room)
        .default_pos(context.content_rect().center() - 0.5 * FIRST_SIZE.min(room))
        .resizable(true)
        .collapsible(true)
        .frame(dialogs::frame(ui))
        .open(&mut shown)
        .show(&context, |ui| contents(ui, session));
    session.queue_view.shown = shown;
    // The window writes its own state while it is drawn.
    if std::mem::take(&mut session.queue_view.folds) {
        fold(&context);
    }
}
