// BoltJointCheck - crates/bjc-app/src/ui/input_fastener.rs
// Form of one bolt beyond its line: sizes, tightening, temperature.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::{HeadKind, StrengthClass};
use bjc_core::data::embedding::{Loading, Roughness};
use bjc_core::data::{strength, thread};
use bjc_core::fastener::Fastener;
use bjc_core::model::ROOM_TEMPERATURE;
use bjc_core::seat::{set_seat, Seat};
use eframe::egui::{self, Ui};

use super::input_assembly::{coarse, fine, hinted_row, row};
use super::input_eccentric::guideline;
use super::{
    cells, input_endurance, input_shank, input_shearing, input_yielding, list_choice, norm_marks,
    seat_choice,
};
use crate::i18n::{fill, tr};
use crate::texts::{loading_text, pitch_name, plain_number, roughness_text, size_name};

const SIZE_WIDTH: f32 = 70.0;
const PITCH_WIDTH: f32 = 120.0;
/// The amount of embedding is stored in mm and edited in micrometres.
const MM_PER_MICROMETRE: f64 = 0.001;
const UNIT_LENGTH: &str = "mm";
const UNIT_STRESS: &str = "MPa";

/// Guide value of the amount of embedding for one line of the table.
pub struct EmbeddingGuide {
    pub roughness: Roughness,
    pub loading: Loading,
    /// Amount of embedding in mm.
    pub amount: f64,
}

/// Menu that sets the amount of embedding to a guide value; it stands at
/// the end of the row of the amount.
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
pub(super) fn size_choice(ui: &mut Ui, fastener: &mut Fastener) {
    let current = fastener.diameter;
    let picked = list_choice::pick(ui, "size", SIZE_WIDTH, current, thread::sizes(), size_name);
    if let Some(diameter) = picked {
        fastener.diameter = diameter;
        fastener.pitch = thread::pitches(diameter)[0];
    }
}

/// Choice among the coarse and the fine pitches of the size.
pub(super) fn pitch_choice(ui: &mut Ui, fastener: &mut Fastener) {
    let diameter = fastener.diameter;
    let name = |pitch| pitch_name(diameter, pitch);
    let pitches = thread::pitches(diameter);
    let picked = list_choice::pick(ui, "pitch", PITCH_WIDTH, fastener.pitch, pitches, name);
    if let Some(pitch) = picked {
        fastener.pitch = pitch;
    }
}

/// A countersunk head takes its bearing diameter from the cone, so its
/// form leaves d_W out. `twin` is the type with the sizes of the standards.
fn sizes(ui: &mut Ui, fastener: &mut Fastener, twin: Option<&Fastener>) {
    let length = UNIT_LENGTH;
    let taken = fastener.standard;
    if fastener.head_kind != HeadKind::Countersunk {
        let standard = twin.map(|twin| twin.head_diameter);
        let value = &mut fastener.head_diameter;
        norm_marks::row(
            ui,
            "assembly.head_diameter",
            length,
            value,
            (standard, taken),
        );
    }
    let standard = twin.map(|twin| twin.hole_diameter);
    let value = &mut fastener.hole_diameter;
    norm_marks::row(
        ui,
        "assembly.hole_diameter",
        length,
        value,
        (standard, taken),
    );
    coarse(
        ui,
        "assembly.shank_length",
        length,
        &mut fastener.shank_length,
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

fn tightening(ui: &mut Ui, fastener: &mut Fastener, guides: &[EmbeddingGuide]) {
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
    cells::formula(ui, tr("assembly.embedding"));
    cells::scaled_number(ui, &mut fastener.embedding, MM_PER_MICROMETRE);
    cells::formula(ui, tr("unit.micrometre"));
    embedding_guides(ui, fastener, guides);
    ui.end_row();
}

/// Operating temperature, thermal expansion and hot modulus of the bolt.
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
    // E_ST matters only away from room temperature.
    if fastener.temperature != ROOM_TEMPERATURE || fastener.modulus_hot.is_some() {
        let derived = fastener.derived_hot_modulus();
        let keys = [
            "assembly.bolt_modulus_hot",
            "assembly.bolt_modulus_hot_hint",
        ];
        guideline(ui, keys, &mut fastener.modulus_hot, Some(derived), "MPa");
    }
}

/// Sets the property class or the material. Where the elastic data differ
/// from those of the class before, modulus and expansion coefficient of the
/// bolt become those of its material.
pub(super) fn set_strength(fastener: &mut Fastener, class: StrengthClass) {
    let elastic = |class| {
        [
            strength::bolt_modulus(class),
            strength::bolt_expansion(class),
        ]
    };
    let before = elastic(fastener.strength);
    fastener.strength = class;
    if elastic(class) != before {
        fastener.modulus_bolt = strength::bolt_modulus(class);
        fastener.expansion = strength::bolt_expansion(class);
    }
}

/// The fields beyond the line of the bolt. `guides` are the guide values of
/// the embedding for this type.
pub fn show(ui: &mut Ui, fastener: &mut Fastener, guides: &[EmbeddingGuide]) {
    let twin = fastener.with_standard_sizes();
    egui::Grid::new("fastener").striped(true).show(ui, |ui| {
        row(ui, "input.name", "", |ui| {
            cells::name(ui, &mut fastener.name)
        });
        hinted_row(ui, "bolt.pitch", "bolt.pitch_hint", "", |ui| {
            pitch_choice(ui, fastener);
        });
        hinted_row(ui, "bolt.seat", "seat.hint", "", |ui| {
            if let Some(seat) = seat_choice::pick(ui, Seat::of(fastener)) {
                set_seat(fastener, seat);
            }
        });
        sizes(ui, fastener, twin.as_ref());
        tightening(ui, fastener, guides);
        thermal(ui, fastener);
    });
    let label = tr("assembly.fitted");
    let hint = tr("assembly.fitted_hint");
    ui.checkbox(&mut fastener.fitted, label).on_hover_text(hint);
    input_yielding::show(ui, fastener);
    input_endurance::show(ui, fastener);
    input_shearing::show(ui, fastener);
    input_shank::show(ui, fastener);
    input_shank::bore_and_radius(ui, fastener);
}
