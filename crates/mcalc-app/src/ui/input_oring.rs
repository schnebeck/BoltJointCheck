// MCalc - crates/mcalc-app/src/ui/input_oring.rs
// Inputs of the O-ring in a ring groove and the values derived from them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every groove with an O-ring shows a block below the groove table: the
//! ring size from the list of flange grooves, the side of the pressure,
//! the medium, the groove sizes of the norm or its own, and the ring force
//! from the hardness or a constant force per length. Below the choices
//! stand the groove of the norm, the installed squeeze and fill with
//! their limits, the squeeze over the tolerance of the cord and the ring
//! force as installed.

use eframe::egui::{self, Ui};
use mcalc_core::data::oring::FILL_MAX;
use mcalc_core::groove::Groove;
use mcalc_core::model::Joint;
use mcalc_core::oring::{
    fill, line_force, size, sizes, squeeze, Medium, ORing, Pressure, RingForce,
};

use super::{cells, list_choice};
use crate::i18n::{fill as fill_text, tr};
use crate::texts::format_number;

const PERCENT: f64 = 100.0;
const SIZE_WIDTH: f32 = 220.0;

/// Text of a size in the list: code, d_1 and d_2.
fn size_text(code: u16) -> String {
    let Some(found) = size(code) else {
        return format!("{code:03}");
    };
    let code = format!("{code:03}");
    let inner = format_number(found.d1, 2);
    let cord = format_number(found.d2, 2);
    fill_text("input.oring_entry", &[&code, &inner, &cord])
}

/// Label of a row with its explanation.
fn label(ui: &mut Ui, key: &'static str, hint: &'static str) {
    let shown = cells::formula(ui, tr(key));
    cells::explained(shown, Some(tr(hint)));
}

/// A row with two choices.
fn choice<T: PartialEq + Copy>(
    ui: &mut Ui,
    keys: [&'static str; 2],
    options: [(T, &'static str); 2],
    value: &mut T,
) {
    label(ui, keys[0], keys[1]);
    ui.horizontal(|ui| {
        for (option, text) in options {
            ui.radio_value(value, option, tr(text));
        }
    });
    ui.end_row();
}

fn choices(ui: &mut Ui, name: &str, ring: &mut ORing) {
    label(ui, "input.oring_size", "input.oring_size_hint");
    let codes = sizes().map(|found| found.code);
    let salt = ("oring_size", name.to_string());
    if let Some(code) = list_choice::pick(ui, salt, SIZE_WIDTH, ring.size, codes, size_text) {
        ring.size = code;
    }
    ui.end_row();
    let pressure = [
        (Pressure::Inside, "input.oring_inside"),
        (Pressure::Outside, "input.oring_outside"),
    ];
    let keys = ["input.oring_pressure", "input.oring_pressure_hint"];
    choice(ui, keys, pressure, &mut ring.pressure);
    let medium = [
        (Medium::Liquid, "input.oring_liquid"),
        (Medium::Gas, "input.oring_gas"),
    ];
    choice(
        ui,
        ["input.oring_medium", "input.oring_medium_hint"],
        medium,
        &mut ring.medium,
    );
    let own = [(false, "input.oring_norm"), (true, "input.oring_own")];
    choice(
        ui,
        ["input.oring_sizes", "input.oring_sizes_hint"],
        own,
        &mut ring.own_sizes,
    );
    let force = [
        (RingForce::Hardness, "input.oring_from_hardness"),
        (RingForce::PerLength, "input.oring_per_length"),
    ];
    choice(
        ui,
        ["input.oring_force", "input.oring_force_hint"],
        force,
        &mut ring.force,
    );
    label(ui, "input.oring_hardness", "input.oring_hardness_hint");
    ui.horizontal(|ui| {
        let hard = ring.force == RingForce::Hardness;
        ui.add_enabled_ui(hard, |ui| cells::number(ui, &mut ring.hardness));
        ui.label(tr("input.oring_shore"));
    });
    ui.end_row();
}

/// The groove of the norm, squeeze, fill and the installed force in words.
fn derived(ui: &mut Ui, groove: &Groove, ring: &ORing) {
    let (Some(found), Some(cord), Some(norm)) = (ring.ring(), ring.cord(), ring.groove()) else {
        return;
    };
    let key = match ring.pressure {
        Pressure::Inside => "input.oring_norm_inside",
        Pressure::Outside => "input.oring_norm_outside",
    };
    let sizes =
        [norm.width, norm.depth, norm.wall, norm.diameter].map(|value| format_number(value, 2));
    let texts: Vec<&str> = sizes.iter().map(String::as_str).collect();
    cells::formula_weak(ui, &fill_text(key, &texts));
    let installed = squeeze(found.d2, groove.depth);
    let filled = fill(found.d2, groove.width, groove.depth);
    let values = [
        installed,
        cord.squeeze_min,
        cord.squeeze_max,
        filled,
        FILL_MAX,
    ]
    .map(|value| format_number(PERCENT * value, 1));
    let texts: Vec<&str> = values.iter().map(String::as_str).collect();
    cells::formula_weak(ui, &fill_text("input.oring_squeeze", &texts));
    let spread = [found.d2 - cord.tolerance, found.d2 + cord.tolerance];
    let values = [
        format_number(cord.tolerance, 2),
        format_number(PERCENT * squeeze(spread[0], groove.depth), 1),
        format_number(PERCENT * squeeze(spread[1], groove.depth), 1),
    ];
    let texts: Vec<&str> = values.iter().map(String::as_str).collect();
    cells::formula_weak(ui, &fill_text("input.oring_tolerance", &texts));
    if ring.force == RingForce::Hardness {
        let line = line_force(ring.modulus(), found.d2, installed);
        let total = line * groove.length();
        let modulus = format_number(ring.modulus(), 1);
        let values = [format_number(line, 2), format_number(total, 0), modulus];
        let texts: Vec<&str> = values.iter().map(String::as_str).collect();
        cells::formula_weak(ui, &fill_text("input.oring_installed", &texts));
    }
}

/// The blocks of all grooves with an O-ring.
pub fn show(ui: &mut Ui, joint: &mut Joint) {
    for body in joint.bodies.iter_mut() {
        let name = body.name.clone();
        let Some(groove) = body.groove.as_mut() else {
            continue;
        };
        let Some(mut ring) = groove.ring else {
            continue;
        };
        ui.add_space(6.0);
        cells::formula_strong(ui, &fill_text("input.oring_title", &[&name]));
        egui::Grid::new(("oring", name.clone()))
            .num_columns(2)
            .show(ui, |ui| {
                choices(ui, &name, &mut ring);
            });
        groove.ring = Some(ring);
        groove.fit();
        derived(ui, groove, &ring);
    }
}
