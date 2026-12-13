// MCalc - crates/mcalc-app/src/ui/input_fastener.rs
// Form of one fastener type: thread, bolt, hole and tightening.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Ui};
use mcalc_core::assembly::{HeadKind, StrengthClass};
use mcalc_core::data::embedding::{Loading, Roughness};
use mcalc_core::data::{strength, thread};
use mcalc_core::fastener::Fastener;

use super::input_assembly::{choice, coarse, fine, hinted_choice, hinted_row, row};
use super::{cells, list_choice};
use crate::i18n::{fill, tr};
use crate::texts::{
    head_kind_text, loading_text, pitch_name, plain_number, roughness_text, size_name,
};

const SIZE_WIDTH: f32 = 70.0;
const PITCH_WIDTH: f32 = 120.0;
/// The amount of embedding is stored in mm and edited in micrometres.
const MM_PER_MICROMETRE: f64 = 0.001;
const UNIT_LENGTH: &str = "mm";
const UNIT_STRESS: &str = "MPa";

/// Button that takes d_W, d_h and the sizes of nut and washers from the
/// standards. It is disabled while the tables hold no entry for the thread
/// diameter and the head of the type.
fn standard_sizes(ui: &mut Ui, fastener: &mut Fastener) {
    let known = fastener.standard_sizes().is_some();
    let caption = cells::formula_caption(ui, tr("assembly.standard_sizes"));
    let button = egui::Button::new(caption);
    let response = ui
        .add_enabled(known, button)
        .on_hover_text(tr("assembly.standard_sizes_hint"))
        .on_disabled_hover_text(tr("assembly.standard_sizes_missing"));
    if response.clicked() {
        fastener.apply_standard_sizes();
    }
}

/// Guide value of the amount of embedding for one line of the table.
pub struct EmbeddingGuide {
    pub roughness: Roughness,
    pub loading: Loading,
    /// Amount of embedding in mm.
    pub amount: f64,
}

/// Menu that sets the amount of embedding to a guide value.
fn embedding_guides(ui: &mut Ui, fastener: &mut Fastener, guides: &[EmbeddingGuide]) {
    ui.menu_button(tr("assembly.embedding_guide"), |ui| {
        for guide in guides {
            let amount = plain_number(guide.amount / MM_PER_MICROMETRE);
            let names = [roughness_text(guide.roughness), loading_text(guide.loading)];
            let entry = fill("assembly.embedding_entry", &[names[0], names[1], &amount]);
            if ui.button(entry).clicked() {
                fastener.embedding = guide.amount;
                ui.close();
            }
        }
    })
    .response
    .on_hover_text(tr("assembly.embedding_hint"));
}

/// Choice of the nominal size. Another size starts with its coarse thread.
fn size_choice(ui: &mut Ui, fastener: &mut Fastener) {
    let current = fastener.diameter;
    let picked = list_choice::pick(ui, "size", SIZE_WIDTH, current, thread::sizes(), size_name);
    if let Some(diameter) = picked {
        fastener.diameter = diameter;
        fastener.pitch = thread::pitches(diameter)[0];
    }
}

/// Choice among the coarse and the fine pitches of the size.
fn pitch_choice(ui: &mut Ui, fastener: &mut Fastener) {
    let diameter = fastener.diameter;
    let name = |pitch| pitch_name(diameter, pitch);
    let pitches = thread::pitches(diameter);
    let picked = list_choice::pick(ui, "pitch", PITCH_WIDTH, fastener.pitch, pitches, name);
    if let Some(pitch) = picked {
        fastener.pitch = pitch;
    }
}

/// A countersunk head takes its bearing diameter from the cone, so its
/// form leaves d_W out.
fn sizes(ui: &mut Ui, fastener: &mut Fastener) {
    let length = UNIT_LENGTH;
    if fastener.head_kind != HeadKind::Countersunk {
        coarse(
            ui,
            "assembly.head_diameter",
            length,
            &mut fastener.head_diameter,
        );
    }
    coarse(
        ui,
        "assembly.hole_diameter",
        length,
        &mut fastener.hole_diameter,
    );
    coarse(
        ui,
        "assembly.shank_length",
        length,
        &mut fastener.shank_length,
    );
    coarse(
        ui,
        "assembly.bolt_length",
        length,
        &mut fastener.bolt_length,
    );
    coarse(
        ui,
        "assembly.outer_diameter",
        length,
        &mut fastener.outer_diameter,
    );
    coarse(
        ui,
        "assembly.base_diameter",
        length,
        &mut fastener.base_diameter,
    );
}

fn tightening(ui: &mut Ui, fastener: &mut Fastener) {
    let modulus = &mut fastener.modulus_bolt;
    coarse(ui, "assembly.modulus_bolt", UNIT_STRESS, modulus);
    fine(
        ui,
        "assembly.friction_thread",
        &mut fastener.friction_thread,
    );
    fine(ui, "assembly.friction_head", &mut fastener.friction_head);
    let factor = &mut fastener.tightening_factor;
    fine(ui, "assembly.tightening_factor", factor);
    fine(ui, "assembly.utilization", &mut fastener.utilization);
    row(ui, "assembly.embedding", tr("unit.micrometre"), |ui| {
        cells::scaled_number(ui, &mut fastener.embedding, MM_PER_MICROMETRE);
    });
}

/// Operating temperature and thermal expansion of the bolt.
fn thermal(ui: &mut Ui, fastener: &mut Fastener) {
    let keys = [
        "assembly.bolt_temperature",
        "assembly.bolt_temperature_hint",
    ];
    hinted_row(ui, keys[0], keys[1], tr("unit.celsius"), |ui| {
        cells::number(ui, &mut fastener.temperature);
    });
    let keys = ["assembly.bolt_expansion", "assembly.bolt_expansion_hint"];
    hinted_row(ui, keys[0], keys[1], tr("unit.expansion"), |ui| {
        cells::number(ui, &mut fastener.expansion);
    });
}

/// The property class; a change between steel and stainless steel sets
/// modulus and expansion coefficient of the bolt to those of its material.
fn strength_choice(ui: &mut Ui, fastener: &mut Fastener) {
    let before = fastener.strength.stainless().is_some();
    let keys = ["assembly.strength", "assembly.strength_hint"];
    let all = &StrengthClass::ALL;
    hinted_choice(
        ui,
        keys,
        &mut fastener.strength,
        all,
        StrengthClass::designation,
    );
    if fastener.strength.stainless().is_some() != before {
        fastener.modulus_bolt = strength::bolt_modulus(fastener.strength);
        fastener.expansion = strength::bolt_expansion(fastener.strength);
    }
}

/// `guides` are the guide values of the embedding for this type.
pub fn show(ui: &mut Ui, fastener: &mut Fastener, guides: &[EmbeddingGuide]) {
    ui.horizontal(|ui| {
        standard_sizes(ui, fastener);
        embedding_guides(ui, fastener, guides);
    });
    egui::Grid::new("fastener").striped(true).show(ui, |ui| {
        row(ui, "input.size", "", |ui| size_choice(ui, fastener));
        row(ui, "input.pitch", UNIT_LENGTH, |ui| {
            pitch_choice(ui, fastener);
        });
        choice(
            ui,
            "assembly.head_kind",
            &mut fastener.head_kind,
            &HeadKind::ALL,
            head_kind_text,
        );
        strength_choice(ui, fastener);
        sizes(ui, fastener);
        tightening(ui, fastener);
        thermal(ui, fastener);
    });
    let label = tr("assembly.fitted");
    let hint = tr("assembly.fitted_hint");
    ui.checkbox(&mut fastener.fitted, label).on_hover_text(hint);
}
