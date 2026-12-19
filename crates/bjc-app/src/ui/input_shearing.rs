// BoltJointCheck - crates/bjc-app/src/ui/input_shearing.rs
// Input of how the bolts of a type carry a transverse load after slipping.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A row of bolts in coarse holes starts with four bolts at the pitch
//! 3 d_h, the lower end of the usual pitches of VDI 2230 Blatt 1, 5.5.6.2.
//! The short edge only matters with the distances kept, so its box shows
//! only then.

use bjc_core::fastener::Fastener;
use bjc_core::shearing::BoltRow;
use eframe::egui::{self, Ui};

use super::cells;
use super::input_assembly::hinted_row;
use crate::i18n::tr;

/// Number of bolts a new row starts with.
const START_COUNT: f64 = 4.0;
/// Pitch of a new row in hole diameters.
const START_PITCH: f64 = 3.0;

fn check(ui: &mut Ui, value: &mut bool, keys: [&'static str; 2]) -> bool {
    ui.checkbox(value, tr(keys[0]))
        .on_hover_text(tr(keys[1]))
        .changed()
}

pub fn show(ui: &mut Ui, fastener: &mut Fastener) {
    let hole = fastener.hole_diameter;
    let shearing = &mut fastener.shearing;
    let mut coarse = shearing.row.is_some();
    if check(ui, &mut coarse, ["shearing.row", "shearing.row_hint"]) {
        shearing.row = coarse.then_some(BoltRow {
            count: START_COUNT,
            pitch: START_PITCH * hole,
        });
    }
    if let Some(row) = shearing.row.as_mut() {
        egui::Grid::new("shearing_row")
            .striped(true)
            .show(ui, |ui| {
                let keys = ["shearing.count", "shearing.count_hint"];
                hinted_row(ui, keys[0], keys[1], "", |ui| {
                    cells::number(ui, &mut row.count);
                });
                let keys = ["shearing.pitch", "shearing.pitch_hint"];
                hinted_row(ui, keys[0], keys[1], "mm", |ui| {
                    cells::number(ui, &mut row.pitch);
                });
            });
    }
    check(
        ui,
        &mut shearing.distances_kept,
        ["shearing.kept", "shearing.kept_hint"],
    );
    if shearing.distances_kept {
        let keys = ["shearing.short_edge", "shearing.short_edge_hint"];
        ui.indent("shearing_edge", |ui| {
            check(ui, &mut shearing.short_edge, keys);
        });
    }
}
