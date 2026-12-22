// BoltJointCheck - crates/bjc-app/src/ui/input_tightening.rs
// Tightening of a fastener type: method, factor, friction, embedding.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The chosen method sets the tightening factor to the upper end of its
//! guide values, which holds without further knowledge of tool and joint.
//! The factor stays open for a value of one's own.

use bjc_core::data::embedding::{Loading, Roughness};
use bjc_core::fastener::Fastener;
use bjc_core::tightening_method::TighteningMethod;
use bjc_core::yielding::BeyondYield;
use eframe::egui::{self, Ui};

use super::input_assembly::{fine, hinted_row};
use super::{cells, input_yielding, list_choice};
use crate::i18n::{fill, tr};
use crate::texts::{loading_text, plain_number, roughness_text};
use crate::tightening_texts::{method_note, method_text};

const METHOD_WIDTH: f32 = 330.0;
/// The amount of embedding is stored in mm and edited in micrometres.
const MM_PER_MICROMETRE: f64 = 0.001;
/// Tightening factor of a bolt that is taken to its yield point, (R5/2).
const FACTOR_BEYOND_YIELD: f64 = 1.0;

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

/// Takes the method over with its tightening factor, and switches the
/// calculation beyond the yield point as the method asks.
pub fn set_method(fastener: &mut Fastener, method: Option<TighteningMethod>) {
    let before = fastener.tightening_method;
    fastener.tightening_method = method;
    let Some(method) = method else {
        return;
    };
    if method.beyond_yield() {
        fastener.tightening_factor = FACTOR_BEYOND_YIELD;
        let friction = fastener.friction_thread;
        let values = || BeyondYield::for_friction(friction);
        fastener.beyond_yield.get_or_insert_with(values);
        return;
    }
    if before.is_some_and(TighteningMethod::beyond_yield) {
        fastener.beyond_yield = None;
    }
    if let Some([_, upper]) = fastener.tightening_guide() {
        fastener.tightening_factor = upper;
    }
}

fn method(ui: &mut Ui, fastener: &mut Fastener) {
    let keys = ["tightening.method", "tightening.method_hint"];
    hinted_row(ui, keys[0], keys[1], "", |ui| {
        let known = TighteningMethod::ALL.into_iter().map(Some);
        let options = std::iter::once(None).chain(known);
        let current = fastener.tightening_method;
        let picked = list_choice::pick(ui, keys[0], METHOD_WIDTH, current, options, method_text);
        if let Some(picked) = picked {
            set_method(fastener, picked);
        }
    });
}

/// A switch of the calculation by hand that contradicts the method leaves
/// the method open.
fn beyond_yield(ui: &mut Ui, fastener: &mut Fastener) {
    let before = fastener.beyond_yield.is_some();
    input_yielding::show(ui, fastener);
    let on = fastener.beyond_yield.is_some();
    let fits = |method: TighteningMethod| method.beyond_yield() == on;
    if on != before && !fastener.tightening_method.is_some_and(fits) {
        fastener.tightening_method = None;
    }
}

pub fn show(ui: &mut Ui, fastener: &mut Fastener, guides: &[EmbeddingGuide]) {
    egui::Grid::new("tightening_method").show(ui, |ui| {
        method(ui, fastener);
    });
    if let Some(note) = method_note(fastener) {
        cells::formula_weak(ui, &note);
    }
    egui::Grid::new("tightening").striped(true).show(ui, |ui| {
        let keys = ["assembly.tightening_factor", "tightening.factor_hint"];
        hinted_row(ui, keys[0], keys[1], "", |ui| {
            cells::number(ui, &mut fastener.tightening_factor);
        });
        fine(
            ui,
            "assembly.friction_thread",
            &mut fastener.friction_thread,
        );
        fine(ui, "assembly.friction_head", &mut fastener.friction_head);
        fine(ui, "assembly.utilization", &mut fastener.utilization);
        cells::formula(ui, tr("assembly.embedding"));
        cells::scaled_number(ui, &mut fastener.embedding, MM_PER_MICROMETRE);
        cells::formula(ui, tr("unit.micrometre"));
        embedding_guides(ui, fastener, guides);
        ui.end_row();
    });
    beyond_yield(ui, fastener);
}
