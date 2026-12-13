// MCalc - crates/mcalc-app/src/ui/input_fittings.rs
// Form for the nut and the washers of the bolting points.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Ui};
use mcalc_core::fastener::Fastener;
use mcalc_core::fittings::{NutClass, Turned, Washer};

use super::cells;
use super::input_assembly::{choice, coarse};
use crate::i18n::tr;
use crate::texts::turned_text;

const UNIT_LENGTH: &str = "mm";
const UNIT_STRESS: &str = "MPa";
/// Bearing diameter in the interface over d_W that the choice starts with.
const INTERFACE_START: f64 = 1.5;

/// Nut of a through-bolt joint and the part that is turned.
fn nut(ui: &mut Ui, fastener: &mut Fastener) {
    egui::Grid::new("nut").striped(true).show(ui, |ui| {
        choice(
            ui,
            "assembly.nut_class",
            &mut fastener.nut.class,
            &NutClass::ALL,
            NutClass::designation,
        );
        coarse(
            ui,
            "assembly.nut_diameter",
            UNIT_LENGTH,
            &mut fastener.nut.bearing_diameter,
        );
        choice(
            ui,
            "assembly.turned",
            &mut fastener.turned,
            &Turned::ALL,
            turned_text,
        );
    });
}

/// Option of a tapped thread joint: bearing surface in the interface that
/// is little larger than the head.
fn tapped(ui: &mut Ui, fastener: &mut Fastener) {
    let mut narrow = fastener.interface_bearing.is_some();
    let label = tr("assembly.interface_mean");
    if ui.checkbox(&mut narrow, label).changed() {
        let start = INTERFACE_START * fastener.head_diameter;
        fastener.interface_bearing = narrow.then_some(start);
    }
    let Some(interface) = &mut fastener.interface_bearing else {
        return;
    };
    ui.indent("interface", |ui| {
        egui::Grid::new("interface").striped(true).show(ui, |ui| {
            coarse(ui, "assembly.interface_bearing", UNIT_LENGTH, interface);
        });
    });
}

/// Checkbox that adds or removes the washer, and its sizes while it exists.
/// A washer that is added takes the sizes of the standard for `diameter` and
/// the limiting surface pressure `limit` of the clamped parts.
fn washer(ui: &mut Ui, key: &'static str, washer: &mut Option<Washer>, diameter: f64, limit: f64) {
    let mut present = washer.is_some();
    if ui.checkbox(&mut present, tr(key)).changed() {
        *washer = present.then(|| Washer::for_size(diameter, limit));
    }
    let Some(washer) = washer else {
        return;
    };
    ui.indent(key, |ui| {
        egui::Grid::new(key).striped(true).show(ui, |ui| {
            coarse(ui, "assembly.washer_inner", UNIT_LENGTH, &mut washer.inner);
            coarse(ui, "assembly.washer_outer", UNIT_LENGTH, &mut washer.outer);
            coarse(
                ui,
                "assembly.washer_thickness",
                UNIT_LENGTH,
                &mut washer.thickness,
            );
            coarse(
                ui,
                "assembly.washer_limit",
                UNIT_STRESS,
                &mut washer.limit_pressure,
            );
            let modulus = &mut washer.modulus;
            coarse(ui, "assembly.washer_modulus", UNIT_STRESS, modulus);
        });
    });
}

/// Nut or tapped thread and washers of one fastener type. `through` tells
/// whether the joint has nuts. `limits` are the limiting surface pressures
/// of the bodies under the head and under the nut; a washer that is added
/// starts with them.
pub fn show(ui: &mut Ui, fastener: &mut Fastener, through: bool, limits: [f64; 2]) {
    cells::formula_strong(ui, tr("input.fittings"));
    if through {
        nut(ui, fastener);
    } else {
        tapped(ui, fastener);
    }
    let diameter = fastener.diameter;
    let head = &mut fastener.washer_head;
    washer(ui, "assembly.washer_head", head, diameter, limits[0]);
    if through {
        let nut = &mut fastener.washer_nut;
        washer(ui, "assembly.washer_nut", nut, diameter, limits[1]);
    }
}
