// BoltJointCheck - crates/bjc-app/src/ui/result_fem.rs
// Result view of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{Color32, TextWrapMode, Ui};

use super::{cells, results};
use crate::fem_basis::paragraphs;
use crate::fem_messages::{failure_text, notes};
use crate::fem_progress::{round_line, step_line};
use crate::fem_run::State;
use crate::fem_tables::tables;
use crate::fem_verify;
use crate::i18n::{fill, tr};
use crate::messages;
use crate::session::Session;
use crate::texts::format_number;

const TABLE_GAP: f32 = 10.0;
/// First index of the table ids; the other calculations count from zero.
const ID_BASE: usize = usize::MAX;

/// Running text that wraps at the visible edge; the tables around it keep
/// their width.
fn paragraph(ui: &mut Ui, text: &str, color: Color32) {
    ui.scope(|ui| {
        ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
        cells::formula_text(ui, text, color);
    });
}

fn finished(ui: &mut Ui, session: &Session, analysis: &bjc_fem::Analysis) {
    let plain = ui.visuals().text_color();
    for text in paragraphs(&session.joint) {
        paragraph(ui, &text, plain);
    }
    for note in notes(&session.joint, analysis) {
        let color = if note.warning {
            ui.visuals().warn_fg_color
        } else {
            ui.visuals().weak_text_color()
        };
        paragraph(ui, &note.text, color);
    }
    let found = tables(&session.joint, analysis);
    for (index, item) in found.iter().enumerate() {
        ui.add_space(TABLE_GAP);
        results::table(ui, (ID_BASE, index), item);
    }
}

/// The single-bolt verification with the loads of the model, or the
/// remark that it waits for them.
fn verification(ui: &mut Ui, session: &Session) {
    if !session.verifies() {
        return;
    }
    ui.add_space(8.0);
    ui.strong(tr("calc.single"));
    let State::Done(outcome) = session.fem.state() else {
        ui.weak(tr("fem.verify_pending"));
        return;
    };
    let Ok(analysis) = outcome else {
        ui.weak(tr("fem.verify_none"));
        return;
    };
    match fem_verify::tables(&session.joint, analysis) {
        Err(error) => {
            let color = ui.visuals().error_fg_color;
            ui.colored_label(color, messages::failure_text(error));
        }
        Ok(found) => {
            let plain = ui.visuals().text_color();
            paragraph(ui, tr("basis.single_fem"), plain);
            for (index, item) in found.iter().enumerate() {
                ui.add_space(TABLE_GAP);
                results::table(ui, (ID_BASE - 1, index), item);
            }
            if let Some(text) = crate::messages::thread_span_note(&found) {
                ui.add_space(TABLE_GAP);
                paragraph(ui, text, plain);
            }
        }
    }
}

/// The load distribution of the finite element method: its progress, its
/// tables with their notes, or the reason why there are none; below it the
/// verification with its loads.
pub fn show(ui: &mut Ui, session: &Session) {
    if !session.fem.enabled {
        return;
    }
    distribution(ui, session);
    verification(ui, session);
}

fn distribution(ui: &mut Ui, session: &Session) {
    ui.add_space(8.0);
    ui.strong(tr("calc.fem"));
    match session.fem.state() {
        State::Idle => {
            ui.weak(tr("fem.idle"));
        }
        State::Running { seconds, progress } => {
            ui.horizontal(|ui| {
                ui.spinner();
                let seconds = format_number(seconds.floor(), 0);
                ui.label(fill("fem.running", &[&seconds]));
            });
            if let Some(progress) = progress {
                ui.label(step_line(&progress));
                if let Some(round) = round_line(&progress) {
                    ui.weak(round);
                }
            }
        }
        State::Done(Err(failure)) => {
            let color = ui.visuals().error_fg_color;
            paragraph(ui, &failure_text(failure), color);
        }
        State::Done(Ok(analysis)) => finished(ui, session, analysis),
    }
}
