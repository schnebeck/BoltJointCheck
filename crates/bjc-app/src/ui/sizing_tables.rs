// BoltJointCheck - crates/bjc-app/src/ui/sizing_tables.rs
// Table of the bolt variants.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! One row for every size and one column for every class. A cell shows the
//! smallest reserve of all checks in the colour of the verdict, or in a
//! word why there is none; the text that appears on it names verdict and
//! check.

use bjc_core::model::Joint;
use bjc_core::sizing::has_bolts;
use bjc_core::table::Cell;
use eframe::egui::{self, Color32, RichText, Ui};

use super::sizing_window::Sheet;
use super::{cells, result_verdict};
use crate::i18n::{fill, tr};
use crate::report::margins;
use crate::sizing::{State, Variant};
use crate::texts::{cell_text, size_name};
use crate::verdict::{FAILED, FULFILLED, UNPROVEN, WARNED};

const CELL_WIDTH: f32 = 74.0;
/// Reserve from which on the table only says that it is ample.
const AMPLE: f64 = 5.0;

/// The label of the localization that names the state.
pub(super) fn state_key(state: State) -> &'static str {
    match state {
        State::Fulfilled => FULFILLED,
        State::Short => WARNED,
        State::Unproven => UNPROVEN,
        State::Failed => FAILED,
        State::LiftsOff => "sizing.lifts_off",
        State::Impossible => "sizing.impossible",
    }
}

pub(super) fn state_color(ui: &Ui, state: State) -> Color32 {
    let visuals = ui.visuals();
    match state {
        State::LiftsOff => visuals.warn_fg_color,
        State::Impossible => visuals.weak_text_color(),
        state => {
            let cell = Cell::Label(state_key(state));
            result_verdict::color(visuals, &cell).unwrap_or(visuals.text_color())
        }
    }
}

/// The reserve of a check. A value on the wrong side of zero has no measure,
/// and beyond a multiple the exact one tells nothing.
pub(super) fn reserve_text(share: f64) -> String {
    if share > AMPLE {
        return tr("sizing.far_above").to_string();
    }
    if share < -1.0 {
        return tr("sizing.far_below").to_string();
    }
    margins::text(Some(share))
}

fn cell_caption(variant: &Variant) -> String {
    let reserve = variant.tightest().and_then(|check| check.reserve);
    match (variant.state, reserve) {
        (State::Impossible, _) => tr("report.no_control").to_string(),
        (State::LiftsOff, _) => tr("sizing.lifts_off_short").to_string(),
        (State::Unproven, _) => tr("sizing.unproven_short").to_string(),
        (_, Some(share)) => reserve_text(share),
        (state, None) => tr(state_key(state)).to_string(),
    }
}

/// Name, verdict and the check that decides.
fn cell_tip(variant: &Variant) -> String {
    let name = variant.name();
    let verdict = tr(state_key(variant.state));
    if variant.state == State::Impossible {
        return fill("sizing.tip", &[&name, verdict, &variant.reason]);
    }
    let Some(check) = variant.tightest() else {
        return fill("verdict.line", &[&name, verdict]);
    };
    let quantity = cell_text(&check.quantity, 0);
    let share = reserve_text(check.reserve.unwrap_or_default());
    let decides = fill("sizing.tightest", &[&check.step, &quantity, &share]);
    fill("sizing.tip", &[&name, verdict, &decides])
}

/// The table of the variants. A click chooses one.
pub(super) fn variants(
    ui: &mut Ui,
    sheet: &Sheet,
    joint: &Joint,
    chosen: &mut Option<(usize, usize)>,
) {
    egui::Grid::new("sizing_variants")
        .striped(true)
        .show(ui, |ui| {
            cells::formula_strong(ui, tr("bolt.size"));
            for class in &sheet.classes {
                let head = RichText::new(class.designation()).strong();
                let height = ui.spacing().interact_size.y;
                ui.add_sized([CELL_WIDTH, height], egui::Label::new(head));
            }
            ui.end_row();
            for row in sheet.rows.clone() {
                ui.label(size_name(sheet.grid[row][0].diameter));
                for (column, variant) in sheet.grid[row].iter().enumerate() {
                    let mut text = RichText::new(cell_caption(variant));
                    text = text.color(state_color(ui, variant.state));
                    let own = has_bolts(joint, variant.diameter, variant.class);
                    if own {
                        text = text.underline().strong();
                    }
                    let place = Some((row, column));
                    let cell = egui::Button::selectable(*chosen == place, text);
                    let cell = ui.add(cell.min_size(egui::vec2(CELL_WIDTH, 0.0)));
                    if cell.clicked() {
                        *chosen = place;
                    }
                    cells::explained(cell, Some(&cell_tip(variant)));
                }
                ui.end_row();
            }
        });
    ui.scope(|ui| {
        ui.set_max_width(CELL_WIDTH * (sheet.classes.len() as f32 + 1.0));
        cells::formula_weak(ui, tr("sizing.legend"));
    });
}
