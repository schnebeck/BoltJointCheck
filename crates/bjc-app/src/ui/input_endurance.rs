// BoltJointCheck - crates/bjc-app/src/ui/input_endurance.rs
// Form of the fatigue strength of a fastener type: rolling of the thread and load cycles.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The thread is rolled before heat treatment unless the box says after.
//! Finite life starts with 10^5 load cycles, within the range 10^4 to
//! 2 10^6 of VDI 2230 Blatt 1, 5.5.3.

use bjc_core::fastener::Fastener;
use eframe::egui::{self, Ui};

use super::cells;
use super::input_assembly::hinted_row;
use crate::i18n::tr;

/// Number of load cycles a new finite life design starts with.
const START_CYCLES: f64 = 1.0e5;

pub fn show(ui: &mut Ui, fastener: &mut Fastener) {
    let endurance = &mut fastener.endurance;
    let label = tr("endurance.rolled_after");
    let hint = tr("endurance.rolled_after_hint");
    ui.checkbox(&mut endurance.rolled_after, label)
        .on_hover_text(hint);
    let mut finite = endurance.cycles.is_some();
    let label = tr("endurance.finite");
    let hint = tr("endurance.finite_hint");
    if ui
        .checkbox(&mut finite, label)
        .on_hover_text(hint)
        .changed()
    {
        endurance.cycles = finite.then_some(START_CYCLES);
    }
    let Some(cycles) = endurance.cycles.as_mut() else {
        return;
    };
    egui::Grid::new("endurance").striped(true).show(ui, |ui| {
        let keys = ["endurance.cycles", "endurance.cycles_hint"];
        hinted_row(ui, keys[0], keys[1], "", |ui| {
            cells::number(ui, cycles);
        });
    });
}
