// BoltJointCheck - crates/bjc-app/src/ui/queue_closing.rs
// Question before the program closes while the queue calculates.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{Context, Id, Modal};

use super::unsaved_dialog;
use crate::i18n::tr;
use crate::session::Session;
use crate::unsaved::Pending;

/// Widest text of the question, in points.
const QUESTION_WIDTH: f32 = 420.0;

/// Asks before the program closes while the queue calculates.
pub(super) fn show(context: &Context, session: &mut Session) {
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
