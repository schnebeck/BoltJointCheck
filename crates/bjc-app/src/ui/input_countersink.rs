// BoltJointCheck - crates/bjc-app/src/ui/input_countersink.rs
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

use bjc_core::fastener::Fastener;
use bjc_core::seat::countersink_for;
use eframe::egui::{self, Ui};

use super::input_assembly::{coarse, row};
use super::{cells, hint, norm_marks};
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
    let twin = fastener.with_standard_sizes();
    let standard = twin.as_ref().and_then(|twin| twin.countersunk);
    let taken = fastener.standard;
    let Some(head) = &mut fastener.countersunk else {
        return;
    };
    let title = cells::formula_strong(ui, tr("assembly.countersink_title"));
    hint::mark_after(ui, &title, "assembly.countersink_hint");
    hint::text(ui, "assembly.countersink_hint");
    ui.indent("countersink", |ui| {
        egui::Grid::new("countersink").striped(true).show(ui, |ui| {
            let length = UNIT_LENGTH;
            let fields: [(&'static str, &mut f64, Option<f64>); 7] = [
                (
                    "assembly.countersink_theoretical",
                    &mut head.head_theoretical,
                    standard.map(|sizes| sizes.head_theoretical),
                ),
                (
                    "assembly.countersink_head_max",
                    &mut head.head_max,
                    standard.map(|sizes| sizes.head_max),
                ),
                (
                    "assembly.countersink_head_min",
                    &mut head.head_min,
                    standard.map(|sizes| sizes.head_min),
                ),
                (
                    "assembly.countersink_height",
                    &mut head.head_height,
                    standard.map(|sizes| sizes.head_height),
                ),
                (
                    "assembly.countersink_transition",
                    &mut head.transition,
                    standard.map(|sizes| sizes.transition),
                ),
                (
                    "assembly.countersink_diameter",
                    &mut head.sink_diameter,
                    standard.map(|sizes| sizes.sink_diameter),
                ),
                (
                    "assembly.countersink_depth",
                    &mut head.sink_depth,
                    standard.map(|sizes| sizes.sink_depth),
                ),
            ];
            for (key, value, sized) in fields {
                norm_marks::row(ui, key, length, value, (sized, taken));
            }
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
