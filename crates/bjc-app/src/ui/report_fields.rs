// BoltJointCheck - crates/bjc-app/src/ui/report_fields.rs
// Entries for the report: the author in the settings, the document in the input.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::document::Document;
use eframe::egui::{self, Grid, TextEdit, Ui};

use super::hint;
use crate::author::Author;
use crate::i18n::tr;

/// Width of a text field, in points.
const WIDTH: f32 = 260.0;
/// Explanation of the section with the document.
const HINT: &str = "document.hint";

fn row(ui: &mut Ui, key: &'static str, value: &mut String) {
    ui.label(tr(key));
    // A grid gives a field no more room than its column has; the size is set.
    let size = [WIDTH, ui.spacing().interact_size.y];
    ui.add_sized(size, TextEdit::singleline(value));
    ui.end_row();
}

/// Who makes the calculation; stands in the settings window.
pub fn author(ui: &mut Ui, author: &mut Author) {
    ui.label(tr("settings.author"));
    Grid::new("author").show(ui, |ui| {
        row(ui, "settings.author_name", &mut author.name);
        row(ui, "settings.author_company", &mut author.company);
        row(ui, "settings.author_department", &mut author.department);
    });
    ui.weak(tr("settings.author_hint"));
}

/// What names the joint on the report; a section of the input that starts
/// closed, since no calculation reads it.
pub fn document(ui: &mut Ui, document: &mut Document) {
    let title = egui::RichText::new(tr("document.title")).heading();
    let shown = egui::CollapsingHeader::new(title)
        .default_open(false)
        .show(ui, |ui| {
            hint::text(ui, HINT);
            Grid::new("document").show(ui, |ui| {
                row(ui, "document.project", &mut document.project);
                row(ui, "document.part", &mut document.part);
                row(ui, "document.drawing", &mut document.drawing);
                row(ui, "document.revision", &mut document.revision);
                row(ui, "document.checker", &mut document.checker);
            });
        });
    hint::mark_after(ui, &shown.header_response, HINT);
    ui.add_space(6.0);
}
