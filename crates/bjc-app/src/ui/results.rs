// BoltJointCheck - crates/bjc-app/src/ui/results.rs
// Result side of the window: findings of the geometry check and result tables.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Ui};

use super::{cells, input_issues, result_checks, result_diagram, result_fem, result_verdict};
use bjc_core::calc::CalcKind;
use bjc_core::model::Joint;
use bjc_core::table::{Cell, ResultTable};
use bjc_core::validate::Issue;

use crate::basis;
use crate::glossary;
use crate::i18n::{fill, tr};
use crate::joint_diagram;
use crate::messages::failure_text;
use crate::session::{CalcRun, Session};
use crate::texts::{cell_text, column_head, table_title};

const TABLE_GAP: f32 = 10.0;

fn issues(ui: &mut Ui, issues: &[Issue]) {
    ui.strong(tr("check.title"));
    if issues.is_empty() {
        ui.label(tr("check.clean"));
    }
    // Running text wraps at the visible edge; the tables keep their width.
    ui.scope(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        input_issues::lines(ui, issues);
    });
}

/// Texts of one column; numbers are padded on the left to a common width.
fn column_texts(table: &ResultTable, index: usize) -> Vec<String> {
    let decimals = table.columns[index].decimals;
    let texts: Vec<String> = table
        .rows
        .iter()
        .map(|row| cell_text(&row[index], decimals))
        .collect();
    let width = texts.iter().map(|text| text.chars().count()).max();
    let width = width.unwrap_or(0);
    texts
        .iter()
        .zip(&table.rows)
        .map(|(text, row)| match row[index] {
            Cell::Number(_) => format!("{text:>width$}"),
            _ => text.clone(),
        })
        .collect()
}

pub(super) fn table(ui: &mut Ui, id: (usize, usize), table: &ResultTable) {
    let columns: Vec<Vec<String>> = (0..table.columns.len())
        .map(|index| column_texts(table, index))
        .collect();
    cells::formula(ui, &table_title(table));
    egui::Grid::new(("result", id))
        .striped(true)
        .show(ui, |ui| {
            for column in &table.columns {
                let head = cells::formula_strong(ui, &column_head(column));
                cells::explained(head, glossary::of_column(column));
            }
            ui.end_row();
            for (row_index, row) in table.rows.iter().enumerate() {
                for ((cell, texts), column) in row.iter().zip(&columns).zip(&table.columns) {
                    let text = &texts[row_index];
                    let verdict = result_verdict::color(ui.visuals(), cell);
                    let shown = match (cell, verdict) {
                        (_, Some(color)) => ui.colored_label(color, text),
                        (Cell::Number(_), None) => ui.monospace(text),
                        (_, None) => cells::formula(ui, text),
                    };
                    cells::explained(shown, glossary::of_entry(column, cell));
                }
                ui.end_row();
            }
        });
}

/// What the calculation takes as given and what it leaves out, as points;
/// folded, since the results come first.
fn points(ui: &mut Ui, joint: &Joint, kind: CalcKind) {
    let folded = egui::CollapsingHeader::new(tr("result.basis")).id_salt(("basis", kind.key()));
    folded.show(ui, |ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        let plain = ui.visuals().text_color();
        for point in basis::taken(kind, joint) {
            cells::formula_text(ui, &fill("basis.point", &[point]), plain);
        }
        if kind == CalcKind::SingleBolt {
            ui.label(tr("basis.omitted"));
            for point in basis::omitted(joint, false) {
                cells::formula_text(ui, &fill("basis.point", &[point]), plain);
            }
        }
    });
}

fn run(ui: &mut Ui, joint: &Joint, run_index: usize, run: &CalcRun) {
    ui.add_space(8.0);
    ui.strong(tr(run.kind.key()));
    match &run.outcome {
        Err(error) => {
            ui.colored_label(ui.visuals().error_fg_color, failure_text(*error));
        }
        Ok(tables) => {
            points(ui, joint, run.kind);
            // One table below the other, in the order of the report.
            for (table_index, item) in tables.iter().enumerate() {
                ui.add_space(TABLE_GAP);
                table(ui, (run_index, table_index), item);
            }
            for drawing in run.diagrams.iter().filter_map(joint_diagram::drawing) {
                ui.add_space(TABLE_GAP);
                result_diagram::show(ui, &drawing);
            }
            if let Some(text) = crate::messages::thread_span_note(tables) {
                ui.add_space(TABLE_GAP);
                cells::formula(ui, text);
            }
            if let Some(text) = crate::bedded_note::note(tables) {
                ui.add_space(TABLE_GAP);
                ui.colored_label(ui.visuals().warn_fg_color, text);
            }
        }
    }
}

pub fn show(ui: &mut Ui, session: &mut Session) {
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Tables keep their width; what does not fit is reached by scrolling.
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.horizontal(|ui| {
                ui.heading(tr("result.title"));
                result_checks::exports(ui, session);
            });
            let Some(checked) = session.checked() else {
                ui.weak(tr("result.pending"));
                return;
            };
            if checked.is_confirmed() {
                result_verdict::show(ui, session, checked);
            }
            issues(ui, &checked.issues);
            if !checked.is_confirmed() {
                ui.label(tr("result.blocked"));
                return;
            }
            result_checks::show(ui, session, checked);
            // The load distribution of the method comes first, then the
            // verification with its loads, then the further calculations.
            result_fem::show(ui, session);
            for (run_index, item) in checked.runs.iter().enumerate() {
                run(ui, &session.joint, run_index, item);
            }
        });
}
