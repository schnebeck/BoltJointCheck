// BoltJointCheck - crates/bjc-app/src/ui/input_counterbore.rs
// Input of the counterbore that takes the head.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fastener::Fastener;
use bjc_core::seat::counterbore_for;
use eframe::egui::{self, Ui};

use super::input_assembly::coarse;
use crate::i18n::tr;

const UNIT_LENGTH: &str = "mm";

pub fn show(ui: &mut Ui, fastener: &mut Fastener) {
    let mut sunk = fastener.counterbore.is_some();
    if ui.checkbox(&mut sunk, tr("assembly.counterbore")).changed() {
        let head = fastener.head_diameter;
        fastener.counterbore = sunk.then(|| counterbore_for(head));
    }
    let Some(bore) = &mut fastener.counterbore else {
        return;
    };
    ui.indent("counterbore", |ui| {
        egui::Grid::new("counterbore").striped(true).show(ui, |ui| {
            let depth = &mut bore.depth;
            coarse(ui, "assembly.counterbore_depth", UNIT_LENGTH, depth);
            let diameter = &mut bore.diameter;
            coarse(ui, "assembly.counterbore_diameter", UNIT_LENGTH, diameter);
        });
    });
}
