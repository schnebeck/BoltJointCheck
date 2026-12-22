// BoltJointCheck - crates/bjc-app/src/ui/queue_table.rs
// Table of the projects in the queue with their results.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A click chooses a project for the buttons below the table, a double
//! click opens it. The text that appears on the result tells the verdict
//! or the errors of the input.

use std::path::PathBuf;

use eframe::egui::{self, Button, Color32, RichText, Ui};

use super::{cells, hint, result_verdict};
use crate::file_messages::shown;
use crate::i18n::tr;
use crate::queue::entry::{Entry, Standing};
use crate::queue::kept::Ending;
use crate::queue::{words, Queue, Status};

const HEAD: [&str; 6] = [
    "queue.project",
    "queue.method",
    "queue.result",
    "queue.tightest",
    "col.reserve",
    "queue.time",
];
const NAME_WIDTH: f32 = 230.0;
const COLUMN_GAP: f32 = 18.0;

fn color(ui: &Ui, status: Status) -> Color32 {
    let visuals = ui.visuals();
    match status {
        Status::Running(_) => visuals.strong_text_color(),
        Status::Waiting => visuals.text_color(),
        Status::Resting(standing) => match standing {
            Standing::Done(Ending::Fulfilled) => result_verdict::green(visuals),
            Standing::Done(Ending::Failed) | Standing::Fault => visuals.error_fg_color,
            Standing::Done(_) => visuals.warn_fg_color,
            Standing::Open | Standing::Stale => visuals.text_color(),
        },
    }
}

/// One line; true when it was clicked twice.
fn line(ui: &mut Ui, queue: &Queue, entry: &Entry, chosen: &mut Option<PathBuf>) -> bool {
    let path = &entry.listed.path;
    let own = chosen.as_ref() == Some(path);
    // An empty text at the right end keeps the name at the left one.
    let button = Button::selectable(own, entry.listed.name.as_str()).right_text("");
    let size = egui::vec2(NAME_WIDTH, 0.0);
    let name = ui.add(button.min_size(size)).on_hover_text(shown(path));
    if name.clicked() {
        *chosen = Some(path.clone());
    }
    let method = ui.label(words::method(entry));
    if entry.look.both_meshes {
        method.on_hover_text(tr("queue.method_both_hint"));
    }
    let status = queue.status(entry);
    ui.horizontal(|ui| {
        if matches!(status, Status::Running(_)) {
            ui.spinner();
        }
        let text = RichText::new(words::status(status)).color(color(ui, status));
        let label = ui.label(text);
        if let (Status::Resting(_), Some(detail)) = (status, words::detail(entry)) {
            label.on_hover_text(detail);
        }
    });
    let record = entry.valid();
    let [check, reserve] = words::tightest(record);
    cells::formula(ui, &check);
    let right = egui::Layout::right_to_left(egui::Align::Center);
    ui.with_layout(right, |ui| ui.label(reserve));
    ui.with_layout(right, |ui| ui.label(words::time(record)));
    ui.end_row();
    name.double_clicked()
}

/// Draws the table and returns the place of a project to open.
pub(super) fn show(ui: &mut Ui, queue: &Queue, chosen: &mut Option<PathBuf>) -> Option<usize> {
    if queue.entries().is_empty() {
        hint::text(ui, "queue.empty");
        return None;
    }
    let mut opened = None;
    egui::Grid::new("queue_projects")
        .striped(true)
        .spacing([COLUMN_GAP, 4.0])
        .show(ui, |ui| {
            for key in HEAD {
                cells::formula_strong(ui, tr(key));
            }
            ui.end_row();
            for index in queue.order() {
                if line(ui, queue, &queue.entries()[index], chosen) {
                    opened = Some(index);
                }
            }
        });
    opened
}
