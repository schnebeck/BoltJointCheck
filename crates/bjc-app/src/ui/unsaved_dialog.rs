// BoltJointCheck - crates/bjc-app/src/ui/unsaved_dialog.rs
// Question on unsaved changes before the input is replaced or the window closes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Closing the window, opening a file, dropping one and loading a sample
//! go through `request`. With unsaved changes the step waits and a window
//! in front of the program asks: save, discard or go back. Saving that
//! does not end with a written file leaves the question open.

use eframe::egui::{Context, Id, Modal, ViewportCommand};

use crate::i18n::{fill, tr};
use crate::session::Session;
use crate::ui::{file_drop, files, queue_files};
use crate::unsaved::Pending;

/// Widest text of the question, in points.
const WIDTH: f32 = 420.0;

/// Carries the step out.
fn perform(context: &Context, session: &mut Session, pending: Pending) {
    match pending {
        Pending::Close => {
            session.closing = true;
            context.send_viewport_cmd(ViewportCommand::Close);
        }
        Pending::New => session.start_new(),
        Pending::Open => files::open(session),
        Pending::Dropped { path, skipped } => file_drop::open(session, &path, &skipped),
        Pending::Kept { project, kept } => queue_files::open_kept(session, &project, &kept),
        Pending::Sample(sample) => files::load_sample(session, sample),
    }
}

/// Carries the step out at once, or lets it wait for the answer when the
/// input has unsaved changes.
pub fn request(context: &Context, session: &mut Session, pending: Pending) {
    if session.modified() {
        session.pending = Some(pending);
    } else {
        perform(context, session, pending);
    }
}

/// Holds the window open when it is asked to close while the queue
/// calculates or with unsaved changes.
pub fn guard_close(context: &Context, session: &mut Session) {
    let asked = context.input(|input| input.viewport().close_requested());
    if !asked || session.closing {
        return;
    }
    if session.queue.is_running() {
        context.send_viewport_cmd(ViewportCommand::CancelClose);
        session.queue_view.closing = true;
    } else if session.modified() {
        context.send_viewport_cmd(ViewportCommand::CancelClose);
        session.pending = Some(Pending::Close);
    }
}

#[derive(Clone, Copy)]
enum Answer {
    Save,
    Discard,
    Back,
}

/// The question with the name of the project file, if there is one.
fn question(session: &Session) -> String {
    match session.file_name() {
        Some(name) => fill("unsaved.file", &[&name]),
        None => tr("unsaved.project").to_string(),
    }
}

/// Draws the question while a step waits and follows the answer.
pub fn show(context: &Context, session: &mut Session) {
    let Some(pending) = session.pending.clone() else {
        return;
    };
    let mut answer = None;
    let modal = Modal::new(Id::unique("unsaved_changes")).show(context, |ui| {
        ui.set_max_width(WIDTH);
        ui.heading(tr("unsaved.title"));
        ui.label(question(session));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let buttons = [
                ("unsaved.save", Answer::Save),
                ("unsaved.discard", Answer::Discard),
                ("unsaved.back", Answer::Back),
            ];
            for (key, choice) in buttons {
                if ui.button(tr(key)).clicked() {
                    answer = Some(choice);
                }
            }
        });
    });
    // The escape key and a click beside the question go back.
    if modal.should_close() && answer.is_none() {
        answer = Some(Answer::Back);
    }
    match answer {
        None => {}
        Some(Answer::Back) => session.pending = None,
        Some(Answer::Discard) => {
            session.pending = None;
            perform(context, session, pending);
        }
        Some(Answer::Save) => {
            files::save(session);
            if !session.modified() {
                session.pending = None;
                perform(context, session, pending);
            }
        }
    }
}
