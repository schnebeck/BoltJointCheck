// BoltJointCheck - crates/bjc-app/src/ui/input_hot_bodies.rs
// Values of the bodies at their operating temperature.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A body at room temperature shows nothing here. Away from it stands its
//! Young's modulus, and above room temperature the strengths that its
//! checks in service read, each with the note that it is missing until the
//! user states it, and the source of what is stated.

use bjc_core::hot_body::{is_hot, needed};
use bjc_core::model::{Body, Joint, ROOM_TEMPERATURE};
use eframe::egui::{self, Ui};

use super::input_assembly::hinted_row;
use super::input_eccentric::{derived_text, guideline};
use super::{canvas, cells, hint};
use crate::i18n::tr;

const UNIT_STRESS: &str = "MPa";
/// The guide value is rounded down to this step in MPa; it is no more
/// accurate than that.
const GUIDE_STEP: f64 = 10.0;
/// Width of the field for the source of the values.
const SOURCE_WIDTH: f32 = 300.0;

/// Whether the body has values in service to show.
fn warm(body: &Body) -> bool {
    body.temperature != ROOM_TEMPERATURE || body.modulus_hot.is_some()
}

/// A strength in service: the stated one, the one of the standard, or the
/// note that it is missing. One's own value starts at zero, which the
/// input check rejects until the user has filled it in.
pub(super) fn strength(
    ui: &mut Ui,
    keys: [&'static str; 2],
    value: &mut Option<f64>,
    standard: Option<f64>,
) {
    hinted_row(ui, keys[0], keys[1], UNIT_STRESS, |ui| {
        ui.horizontal(|ui| {
            let mut own = value.is_some();
            match (&mut *value, standard) {
                (Some(value), _) => cells::number(ui, value),
                (None, Some(standard)) => {
                    ui.label(derived_text(standard));
                }
                (None, None) => {
                    ui.colored_label(ui.visuals().warn_fg_color, tr("material.unknown"));
                }
            }
            let check = ui.checkbox(&mut own, tr("eccentric.own"));
            let check = check.on_hover_text(tr("material.own_hint"));
            if check.changed() {
                *value = own.then(|| standard.unwrap_or(0.0));
            }
        });
    });
}

/// Up to which temperature the stated values hold and where they come from.
fn origin(ui: &mut Ui, body: &mut Body) {
    let keys = ["material.up_to", "material.up_to_hint"];
    hinted_row(ui, keys[0], keys[1], tr("unit.celsius"), |ui| {
        cells::number(ui, &mut body.hot.up_to);
    });
    let keys = ["material.source", "material.source_hint"];
    hinted_row(ui, keys[0], keys[1], "", |ui| {
        let field = egui::TextEdit::singleline(&mut body.hot.source);
        // The column of a grid would narrow the desired width.
        let field = field
            .clip_text(false)
            .min_size(egui::vec2(SOURCE_WIDTH, 0.0));
        ui.add(field);
    });
}

fn strengths(ui: &mut Ui, body: &mut Body, needed: bjc_core::hot_body::Needed) {
    let before = body.hot.stated();
    let estimate = body.estimated_limit_pressure();
    let standard = body.derived_hot_proof_stress();
    let hot = &mut body.hot;
    if needed.pressure || hot.limit_pressure.is_some() {
        let keys = ["material.limit_hot", "material.limit_hot_hint"];
        strength(ui, keys, &mut hot.limit_pressure, None);
        if let Some(value) = estimate {
            let keys = ["material.estimate", "material.estimate_hint"];
            hinted_row(ui, keys[0], keys[1], UNIT_STRESS, |ui| {
                let rounded = (value / GUIDE_STEP).floor() * GUIDE_STEP;
                ui.weak(derived_text(rounded));
            });
        }
    }
    if needed.thread || hot.tensile_strength.is_some() {
        let keys = ["material.tensile_hot", "material.thread_hot_hint"];
        let value = &mut hot.tensile_strength;
        strength(ui, keys, value, None);
    }
    if needed.thread || hot.shear_strength.is_some() {
        let keys = ["material.shear_hot", "material.thread_hot_hint"];
        strength(ui, keys, &mut hot.shear_strength, None);
    }
    if needed.wall || hot.proof_stress.is_some() {
        let keys = ["material.proof_hot", "material.proof_hot_hint"];
        let value = &mut hot.proof_stress;
        strength(ui, keys, value, standard);
    }
    // The first stated value holds for the temperature it is stated at.
    if !before && body.hot.stated() {
        body.hot.up_to = body.hot.up_to.max(body.temperature);
    }
    if body.hot.stated() {
        origin(ui, body);
    }
}

pub fn show(ui: &mut Ui, joint: &mut Joint) {
    if !joint.bodies.iter().any(warm) {
        return;
    }
    let count = joint.bodies.len();
    let needs: Vec<_> = (0..count).map(|index| needed(joint, index)).collect();
    ui.label(tr("material.hot_title"));
    if joint.bodies.iter().any(|body| is_hot(body.temperature)) {
        hint::text(ui, "material.hot_hint");
    }
    for (index, body) in joint.bodies.iter_mut().enumerate() {
        if !warm(body) {
            continue;
        }
        canvas::body_label(ui, index, &body.name);
        let grid = egui::Grid::new(("hot_body", index)).striped(true);
        grid.show(ui, |ui| {
            let derived = body.derived_hot_modulus();
            let keys = ["material.modulus_hot", "material.modulus_hot_hint"];
            guideline(ui, keys, &mut body.modulus_hot, Some(derived), UNIT_STRESS);
            if is_hot(body.temperature) {
                strengths(ui, body, needs[index]);
            }
        });
    }
}
