// BoltJointCheck - crates/bjc-app/src/ui/result_checks.rs
// Overview of the checks and the export of the results.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The overview shows the table of the first page of the report: every
//! check with its value, the required one, the reserve and the bolt that
//! decides. The tables of the calculations follow below it.

use eframe::egui::{self, Button, Ui};

use super::{cells, files, result_verdict};
use crate::i18n::tr;
use crate::report::safeties;
use crate::session::{Checked, Session};
use crate::verified::check_tables;

const TABLE_GAP: f32 = 10.0;

/// Buttons that write the results into a file.
pub(super) fn exports(ui: &mut Ui, session: &mut Session) {
    let ready = session.is_confirmed() && !session.computes();
    let buttons = [
        ("result.pdf", "result.pdf_hint", files::Export::Pdf),
        ("result.csv", "result.csv_hint", files::Export::Csv),
    ];
    for (caption, hint, kind) in buttons {
        let button = ui
            .add_enabled(ready, Button::new(tr(caption)))
            .on_hover_text(tr(hint))
            .on_disabled_hover_text(tr("file.report_blocked"));
        if button.clicked() {
            files::export(session, kind);
        }
    }
}

/// The overview; nothing without a verification.
pub(super) fn show(ui: &mut Ui, session: &Session, checked: &Checked) {
    let tables = check_tables(session, checked);
    if tables.is_empty() {
        return;
    }
    let (found, _) = safeties::table(session, checked, &tables);
    // The verdict comes first: it stays in sight in a narrow panel.
    let mut order: Vec<usize> = (0..found.head.len()).collect();
    order.rotate_right(1);
    ui.add_space(TABLE_GAP);
    ui.strong(tr("report.safeties"));
    egui::Grid::new("checks").striped(true).show(ui, |ui| {
        for &column in &order {
            cells::formula_strong(ui, &found.head[column]);
        }
        ui.end_row();
        for row in &found.rows {
            for &column in &order {
                let text = &row[column];
                match result_verdict::color_of(ui.visuals(), text) {
                    Some(color) => ui.colored_label(color, text),
                    None => cells::formula(ui, text),
                };
            }
            ui.end_row();
        }
    });
}
