// BoltJointCheck - crates/bjc-app/src/ui/method_choice.rs
// Choice of the method of the load distribution within the coverage of the model calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A joint outside the coverage of the model calculation is distributed
//! with the FE calculation only: the model calculation cannot be chosen,
//! and a note lists each reason in plain words.

use bjc_core::coverage::Limit;
use eframe::egui::Ui;

use super::cells;
use crate::i18n::{fill, tr};
use crate::texts::format_number;

/// Plain-language reason for one limit.
pub fn limit_text(limit: &Limit) -> String {
    match limit {
        Limit::MixedDiameters => tr("coverage.mixed").to_string(),
        Limit::MomentNotCarried => tr("coverage.moment").to_string(),
        Limit::Countersunk(name) => fill("coverage.countersunk", &[name]),
        Limit::EccentricWidth(name, width, limit) => {
            let width = format_number(*width, 1);
            let limit = format_number(*limit, 1);
            fill("coverage.eccentric", &[name, &width, &limit])
        }
        Limit::Groove(name) => fill("coverage.groove", &[name]),
        Limit::LiftOff(name, axial, limit) => {
            let axial = format_number(*axial, 0);
            let limit = format_number(*limit, 0);
            fill("coverage.lift_off", &[name, &axial, &limit])
        }
    }
}

/// The two methods; the model calculation only while the joint lies
/// inside its coverage.
pub fn show(ui: &mut Ui, limits: &[Limit], fem: &mut bool) {
    ui.label(tr("calc.method"));
    let covered = limits.is_empty();
    ui.add_enabled_ui(covered, |ui| {
        let rigid = ui.radio_value(fem, false, tr("calc.rigid"));
        let rigid = rigid.on_hover_text(tr("calc.rigid_hint"));
        rigid.on_disabled_hover_text(tr("coverage.disabled"));
    });
    let chosen = ui.radio_value(fem, true, tr("calc.fem"));
    chosen.on_hover_text(tr("calc.fem_hint"));
    if covered {
        return;
    }
    cells::formula_weak(ui, tr("coverage.note"));
    for limit in limits {
        cells::formula_weak(ui, &fill("coverage.item", &[&limit_text(limit)]));
    }
}
