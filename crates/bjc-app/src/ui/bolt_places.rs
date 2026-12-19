// BoltJointCheck - crates/bjc-app/src/ui/bolt_places.rs
// Table of the bolts that the patterns yield, with the place of every axis.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every calculation takes the bolts from `Joint::bolts`; this table shows
//! exactly that list.

use bjc_core::fastener::Fastener;
use bjc_core::model::Bolt;
use eframe::egui::{self, Ui};

use super::{cells, hint};
use crate::i18n::{fill, tr};
use crate::texts::{plain_number, thread_name};

const UNIT_LENGTH: &str = "mm";
/// Share of the window height the list fills before it scrolls.
const LIST_SHARE: f32 = 0.75;

/// Column heads, also for the report.
pub fn head() -> Vec<String> {
    vec![
        tr("input.bolt").to_string(),
        cells::with_unit("x", UNIT_LENGTH),
        cells::with_unit("z", UNIT_LENGTH),
        tr("input.fastener").to_string(),
        tr("input.thread").to_string(),
    ]
}

/// Texts of the row of one bolt, also for the report: its place, the name of
/// its fastener type and the thread of that type.
pub fn row(bolt: &Bolt, fasteners: &[Fastener]) -> Vec<String> {
    let kind = fasteners.get(bolt.fastener);
    let missing = tr("fastener.missing");
    vec![
        bolt.name.clone(),
        plain_number(bolt.x),
        plain_number(bolt.z),
        kind.map_or(missing, |kind| kind.name.as_str()).to_string(),
        kind.map_or_else(String::new, |kind| thread_name(kind.diameter, kind.pitch)),
    ]
}

pub fn show(ui: &mut Ui, bolts: &[Bolt], fasteners: &[Fastener]) {
    let count = bolts.len().to_string();
    let title = fill("input.bolt_places_count", &[&count]);
    let shown = egui::CollapsingHeader::new(title)
        .id_salt("bolt_places")
        .default_open(true)
        .show(ui, |ui| {
            hint::text(ui, "input.bolt_places_hint");
            // Below the first screen of the input the room left in the
            // viewport is small; the least height keeps the list whole.
            let height = ui.ctx().content_rect().height() * LIST_SHARE;
            egui::ScrollArea::vertical()
                .id_salt("bolt_places_list")
                .max_height(height)
                .min_scrolled_height(height)
                .show(ui, |ui| {
                    egui::Grid::new("bolt_places").striped(true).show(ui, |ui| {
                        cells::head(ui, &head());
                        for bolt in bolts {
                            for text in row(bolt, fasteners) {
                                ui.label(text);
                            }
                            ui.end_row();
                        }
                    });
                });
        });
    hint::mark_after(ui, &shown.header_response, "input.bolt_places_hint");
}
