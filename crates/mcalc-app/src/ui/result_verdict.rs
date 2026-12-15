// MCalc - crates/mcalc-app/src/ui/result_verdict.rs
// The overall verdict of the verification above the results.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every verification row of the result tables ends in "erfüllt" or "nicht
//! erfüllt". The verdict counts them over all calculations, the one with
//! the loads of the finite element method included: green when every row
//! holds, red with the failing rows named, and red as well when a
//! calculation broke off. Rows without a verdict, such as those without a
//! load, do not count.

use eframe::egui::{self, Color32, Ui, Visuals};
use mcalc_core::table::{Cell, ResultTable};

use super::cells;
use crate::fem_run::State;
use crate::fem_verify;
use crate::i18n::{fill, tr};
use crate::session::{Checked, Session};
use crate::texts::{cell_text, table_title};

const FULFILLED: &str = "verdict.fulfilled";
const FAILED: &str = "verdict.failed";
const STROKE_WIDTH: f32 = 1.5;
const MARGIN: f32 = 8.0;

/// Colour of a verdict cell; none for other cells.
pub fn color(visuals: &Visuals, cell: &Cell) -> Option<Color32> {
    match cell {
        Cell::Label(key) if *key == FULFILLED => Some(green(visuals)),
        Cell::Label(key) if *key == FAILED => Some(visuals.error_fg_color),
        _ => None,
    }
}

fn green(visuals: &Visuals) -> Color32 {
    if visuals.dark_mode {
        Color32::from_rgb(110, 200, 120)
    } else {
        Color32::from_rgb(30, 125, 55)
    }
}

#[derive(Default)]
struct Tally {
    fulfilled: usize,
    /// Step, quantity and table of each failing row.
    failed: Vec<String>,
    broken: bool,
    pending: bool,
}

impl Tally {
    fn count(&mut self, tables: &[ResultTable]) {
        for table in tables {
            for row in &table.rows {
                if row.contains(&Cell::Label(FULFILLED)) {
                    self.fulfilled += 1;
                }
                if row.contains(&Cell::Label(FAILED)) {
                    let step = row.first().map_or(String::new(), |cell| cell_text(cell, 0));
                    let quantity = row.get(1).map_or(String::new(), |cell| cell_text(cell, 0));
                    let place = table_title(table);
                    self.failed.push(format!("{step} {quantity} – {place}"));
                }
            }
        }
    }
}

fn tally(session: &Session, checked: &Checked) -> Tally {
    let mut tally = Tally::default();
    for run in &checked.runs {
        match &run.outcome {
            Ok(tables) => tally.count(tables),
            Err(_) => tally.broken = true,
        }
    }
    if session.fem.enabled && session.verifies() {
        match session.fem.state() {
            State::Done(Ok(analysis)) => match fem_verify::tables(&session.joint, analysis) {
                Ok(tables) => tally.count(&tables),
                Err(_) => tally.broken = true,
            },
            State::Done(Err(_)) => tally.broken = true,
            State::Idle | State::Running { .. } => tally.pending = true,
        }
    }
    tally
}

fn banner(ui: &mut Ui, color: Color32, add: impl FnOnce(&mut Ui)) {
    egui::Frame::group(ui.style())
        .stroke((STROKE_WIDTH, color))
        .inner_margin(MARGIN)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui);
        });
}

/// The verdict above the results; nothing while no row has one.
pub fn show(ui: &mut Ui, session: &Session, checked: &Checked) {
    let tally = tally(session, checked);
    let total = tally.fulfilled + tally.failed.len();
    let red = ui.visuals().error_fg_color;
    if !tally.failed.is_empty() || tally.broken {
        banner(ui, red, |ui| {
            if !tally.failed.is_empty() {
                let counts = [tally.failed.len().to_string(), total.to_string()];
                let text = fill("verdict.some_failed", &[&counts[0], &counts[1]]);
                ui.colored_label(red, egui::RichText::new(text).strong());
                for line in &tally.failed {
                    cells::formula_text(ui, line, red);
                }
            }
            if tally.broken {
                ui.colored_label(red, egui::RichText::new(tr("verdict.broken")).strong());
            }
        });
    } else if tally.pending {
        ui.weak(tr("verdict.pending"));
    } else if total > 0 {
        let green = green(ui.visuals());
        banner(ui, green, |ui| {
            let text = fill("verdict.all_fulfilled", &[&total.to_string()]);
            ui.colored_label(green, egui::RichText::new(text).strong());
        });
    }
}
