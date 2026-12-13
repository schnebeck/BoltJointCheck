// MCalc - crates/mcalc-app/src/ui/input_countersink.rs
// Input of the head and the countersink of a countersunk head.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A countersunk head starts with the sizes of ISO 10642 and the
//! countersink form F of DIN 74-1 for its nominal diameter; outside these
//! tables it starts with the sizes of M10 scaled by the nominal diameter.
//! The substitutional bearing diameter d_W follows from the sizes and is
//! shown, not edited.

use eframe::egui::{self, Ui};
use mcalc_core::fastener::Fastener;
use mcalc_core::seat::countersink_for;

use super::cells;
use super::input_assembly::{coarse, row};
use crate::i18n::tr;
use crate::texts::plain_number;

const UNIT_LENGTH: &str = "mm";

/// Fields of the head and the countersink; a type without them gets the
/// start sizes, and a counterbore gives way to the countersink.
pub fn show(ui: &mut Ui, fastener: &mut Fastener) {
    if fastener.countersunk.is_none() {
        fastener.countersunk = countersink_for(fastener.diameter);
        fastener.counterbore = None;
    }
    let bearing = fastener.cone().map(|cone| cone.bearing_diameter());
    let Some(head) = &mut fastener.countersunk else {
        return;
    };
    cells::formula_weak(ui, tr("assembly.countersink_hint"));
    ui.indent("countersink", |ui| {
        egui::Grid::new("countersink").striped(true).show(ui, |ui| {
            let length = UNIT_LENGTH;
            coarse(
                ui,
                "assembly.countersink_theoretical",
                length,
                &mut head.head_theoretical,
            );
            coarse(
                ui,
                "assembly.countersink_head_max",
                length,
                &mut head.head_max,
            );
            coarse(
                ui,
                "assembly.countersink_head_min",
                length,
                &mut head.head_min,
            );
            coarse(
                ui,
                "assembly.countersink_height",
                length,
                &mut head.head_height,
            );
            coarse(
                ui,
                "assembly.countersink_transition",
                length,
                &mut head.transition,
            );
            coarse(
                ui,
                "assembly.countersink_diameter",
                length,
                &mut head.sink_diameter,
            );
            coarse(
                ui,
                "assembly.countersink_depth",
                length,
                &mut head.sink_depth,
            );
            let degree = tr("unit.degree");
            coarse(ui, "assembly.countersink_angle", degree, &mut head.angle);
            if let Some(bearing) = bearing {
                row(ui, "assembly.countersink_bearing", length, |ui| {
                    ui.label(plain_number(bearing));
                });
            }
        });
    });
}
