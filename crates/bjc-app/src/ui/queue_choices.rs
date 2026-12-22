// BoltJointCheck - crates/bjc-app/src/ui/queue_choices.rs
// Folder, reports and time limit of the queue.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{Button, DragValue, Label, Ui};

use crate::file_messages::shown;
use crate::i18n::tr;
use crate::opening::show_outside;
use crate::queue::Queue;

const SECONDS_PER_MINUTE: u64 = 60;
const MOST_MINUTES: u64 = 1440;
/// Room for the buttons behind the folder, in points.
const BUTTON_ROOM: f32 = 220.0;

fn folder(ui: &mut Ui, queue: &mut Queue) {
    let Some(path) = queue.plan().folder.clone() else {
        return;
    };
    ui.horizontal(|ui| {
        ui.label(tr("queue.results_in"));
        let room = (ui.available_width() - BUTTON_ROOM).max(BUTTON_ROOM);
        let text = shown(&path);
        ui.scope(|ui| {
            ui.set_max_width(room);
            ui.add(Label::new(&text).truncate());
        });
        let change = ui.add_enabled(!queue.is_running(), Button::new(tr("queue.change")));
        if change.clicked() {
            let near = path.parent().unwrap_or(&path);
            let dialog = rfd::FileDialog::new().set_directory(near);
            if let Some(found) = dialog.set_title(tr("queue.folder_title")).pick_folder() {
                queue.set_folder(found);
            }
        }
        let open = ui.add_enabled(path.is_dir(), Button::new(tr("queue.open_folder")));
        if open.clicked() {
            if let Err(error) = show_outside(&path) {
                queue.message = Some(format!("{text}: {error}"));
            }
        }
    });
}

/// The choices count for the next start, so they rest while one runs.
pub(super) fn show(ui: &mut Ui, queue: &mut Queue) {
    folder(ui, queue);
    let free = !queue.is_running();
    let plan = queue.plan_mut();
    ui.add_enabled_ui(free, |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut plan.pdf, tr("queue.pdf"));
            ui.checkbox(&mut plan.csv, tr("queue.csv"));
            ui.separator();
            let label = ui.label(tr("queue.limit"));
            let mut minutes = plan.limit.div_ceil(SECONDS_PER_MINUTE);
            let field = DragValue::new(&mut minutes)
                .range(1..=MOST_MINUTES)
                .suffix(tr("queue.limit_unit"));
            let field = ui.add(field).labelled_by(label.id);
            if field.on_hover_text(tr("queue.limit_hint")).changed() {
                plan.limit = minutes * SECONDS_PER_MINUTE;
            }
            ui.separator();
            ui.checkbox(&mut plan.awake, tr("queue.awake"))
                .on_hover_text(tr("queue.awake_hint"));
        });
    });
}
