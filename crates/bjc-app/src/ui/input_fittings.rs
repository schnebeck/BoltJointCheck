// BoltJointCheck - crates/bjc-app/src/ui/input_fittings.rs
// Form for the nut and the washers of the bolting points.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fastener::Fastener;
use bjc_core::fittings::{NutClass, Turned, Washer};
use bjc_core::hot_body::is_hot;
use eframe::egui::{self, Ui};

use super::input_assembly::{choice, coarse};
use super::{hint, input_hot_bodies, norm_marks};
use crate::i18n::tr;
use crate::texts::turned_text;

const UNIT_LENGTH: &str = "mm";
const UNIT_STRESS: &str = "MPa";
/// Bearing diameter in the interface over d_W that the choice starts with.
const INTERFACE_START: f64 = 1.5;

/// Nut of a through-bolt joint and the part that is turned.
fn nut(ui: &mut Ui, fastener: &mut Fastener, twin: Option<&Fastener>) {
    let taken = fastener.standard;
    let standard = twin.map(|twin| twin.nut.bearing_diameter);
    egui::Grid::new("nut").striped(true).show(ui, |ui| {
        choice(
            ui,
            "assembly.nut_class",
            &mut fastener.nut.class,
            &NutClass::ALL,
            NutClass::designation,
        );
        let value = &mut fastener.nut.bearing_diameter;
        norm_marks::row(
            ui,
            "assembly.nut_diameter",
            UNIT_LENGTH,
            value,
            (standard, taken),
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
/// The sizes of the standards for one washer and whether the type took them over.
struct Normed<'a> {
    washer: Option<&'a Washer>,
    taken: bool,
    /// The bolt and its washers run above room temperature.
    hot: bool,
}

fn washer(
    ui: &mut Ui,
    key: &'static str,
    washer: &mut Option<Washer>,
    [diameter, limit]: [f64; 2],
    normed: Normed,
) {
    let mut present = washer.is_some();
    if ui.checkbox(&mut present, tr(key)).changed() {
        *washer = present.then(|| Washer::for_size(diameter, limit));
    }
    let Some(washer) = washer else {
        return;
    };
    ui.indent(key, |ui| {
        egui::Grid::new(key).striped(true).show(ui, |ui| {
            let Normed { taken, hot, .. } = normed;
            let inner = normed.washer.map(|twin| twin.inner);
            let outer = normed.washer.map(|twin| twin.outer);
            let thickness = normed.washer.map(|twin| twin.thickness);
            let length = UNIT_LENGTH;
            norm_marks::row(
                ui,
                "assembly.washer_inner",
                length,
                &mut washer.inner,
                (inner, taken),
            );
            norm_marks::row(
                ui,
                "assembly.washer_outer",
                length,
                &mut washer.outer,
                (outer, taken),
            );
            let value = &mut washer.thickness;
            norm_marks::row(
                ui,
                "assembly.washer_thickness",
                length,
                value,
                (thickness, taken),
            );
            coarse(
                ui,
                "assembly.washer_limit",
                UNIT_STRESS,
                &mut washer.limit_pressure,
            );
            if hot || washer.limit_pressure_hot.is_some() {
                let keys = [
                    "assembly.washer_limit_hot",
                    "assembly.washer_limit_hot_hint",
                ];
                let value = &mut washer.limit_pressure_hot;
                input_hot_bodies::strength(ui, keys, value, None);
            }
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
    let twin = fastener.with_standard_sizes();
    let twin = twin.as_ref();
    hint::text(ui, "input.fittings_hint");
    if through {
        nut(ui, fastener, twin);
    } else {
        tapped(ui, fastener);
    }
    let diameter = fastener.diameter;
    let taken = fastener.standard;
    let hot = is_hot(fastener.temperature);
    let normed = Normed {
        washer: twin.and_then(|twin| twin.washer_head.as_ref()),
        taken,
        hot,
    };
    let head = &mut fastener.washer_head;
    washer(
        ui,
        "assembly.washer_head",
        head,
        [diameter, limits[0]],
        normed,
    );
    if through {
        let normed = Normed {
            washer: twin.and_then(|twin| twin.washer_nut.as_ref()),
            taken,
            hot,
        };
        let nut = &mut fastener.washer_nut;
        washer(
            ui,
            "assembly.washer_nut",
            nut,
            [diameter, limits[1]],
            normed,
        );
    }
}
