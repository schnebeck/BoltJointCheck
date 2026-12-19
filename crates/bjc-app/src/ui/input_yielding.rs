// BoltJointCheck - crates/bjc-app/src/ui/input_yielding.rs
// Switch and values of a bolt tightened beyond the yield point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The switch starts with the largest friction in the thread mu_Gmin +
//! 0.06 and the hardening coefficient 1.15 of example B4 of VDI 2230
//! Blatt 1.

use bjc_core::fastener::Fastener;
use bjc_core::yielding::BeyondYield;
use eframe::egui::{self, Ui};

use super::cells;
use super::input_assembly::hinted_row;
use crate::i18n::tr;

pub fn show(ui: &mut Ui, fastener: &mut Fastener) {
    let mut on = fastener.beyond_yield.is_some();
    let label = tr("yielding.switch");
    let hint = tr("yielding.switch_hint");
    if ui.checkbox(&mut on, label).on_hover_text(hint).changed() {
        fastener.beyond_yield = on.then(|| BeyondYield::for_friction(fastener.friction_thread));
    }
    let Some(values) = fastener.beyond_yield.as_mut() else {
        return;
    };
    egui::Grid::new("beyond_yield")
        .striped(true)
        .show(ui, |ui| {
            let keys = ["yielding.friction_max", "yielding.friction_max_hint"];
            hinted_row(ui, keys[0], keys[1], "", |ui| {
                cells::number(ui, &mut values.friction_thread_max);
            });
            let keys = ["yielding.hardening", "yielding.hardening_hint"];
            hinted_row(ui, keys[0], keys[1], "", |ui| {
                cells::number(ui, &mut values.hardening);
            });
        });
}
