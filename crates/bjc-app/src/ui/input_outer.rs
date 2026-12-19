// BoltJointCheck - crates/bjc-app/src/ui/input_outer.rs
// Choice of the outside diameter D_A: one value per type or one per bolt.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fastener::Fastener;
use eframe::egui::Ui;

use super::cells;
use crate::i18n::{fill, tr};
use crate::texts::format_number;

/// `derived` holds name and D_A from the geometry of every bolt of the
/// type; with the box ticked the verification takes these values.
pub fn show(ui: &mut Ui, fastener: &mut Fastener, derived: &[(String, Option<f64>)]) {
    let label = cells::formula_caption(ui, tr("assembly.outer_derived"));
    let hint = tr("assembly.outer_derived_hint");
    ui.checkbox(&mut fastener.outer_derived, label)
        .on_hover_text(hint);
    let entry = |(name, value): &(String, Option<f64>)| {
        let shown = value.map_or("-".to_string(), |value| format_number(value, 1));
        format!("{name}: {shown}")
    };
    let listed: Vec<String> = derived.iter().map(entry).collect();
    if !listed.is_empty() {
        let text = fill("assembly.outer_derived_values", &[&listed.join(", ")]);
        cells::formula_weak(ui, &text);
    }
}
