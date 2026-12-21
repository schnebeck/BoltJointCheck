// BoltJointCheck - crates/bjc-app/src/ui/bolt_line.rs
// The line of a bolt under its pattern: kind and main sizes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Size, head with its standard, property class and length of the bolt
//! stay in view, followed by the button that takes the sizes of the
//! standards over. Pitch and seat follow the standard as well and open as
//! rows of the remaining values. Every change shows in the drawing at once.

use bjc_core::assembly::{HeadKind, StrengthClass};
use bjc_core::data::strength;
use bjc_core::fastener::Fastener;
use bjc_core::seat::{set_seat, Seat};
use eframe::egui::{self, Ui};

use super::{cells, input_fastener, list_choice};
use crate::i18n::{fill, tr};
use crate::texts::plain_number;

const KIND_WIDTH: f32 = 150.0;
const CLASS_WIDTH: f32 = 90.0;

pub fn kind_text(kind: HeadKind) -> &'static str {
    match kind {
        HeadKind::Hexagon => tr("bolt.kind_hexagon"),
        HeadKind::Socket => tr("bolt.kind_socket"),
        HeadKind::Countersunk => tr("bolt.kind_countersunk"),
    }
}

/// Gives the bolt another head. A countersunk head takes its countersink,
/// a head that leaves it bears on the face.
fn set_kind(fastener: &mut Fastener, kind: HeadKind) {
    if kind == HeadKind::Countersunk {
        set_seat(fastener, Seat::Countersink);
        return;
    }
    if fastener.head_kind == HeadKind::Countersunk {
        set_seat(fastener, Seat::Face);
    }
    fastener.head_kind = kind;
}

fn label(ui: &mut Ui, key: &'static str, hint: &'static str) {
    cells::formula(ui, tr(key)).on_hover_text(tr(hint));
}

/// The button that takes d_W, d_h and the sizes of head, nut and washers
/// from the standards; disabled without a table entry.
fn standard_button(ui: &mut Ui, fastener: &mut Fastener) {
    let known = fastener.standard_sizes().is_some();
    let button = egui::Button::new(tr("assembly.standard_sizes"));
    let response = ui
        .add_enabled(known, button)
        .on_hover_text(tr("assembly.standard_sizes_hint"))
        .on_disabled_hover_text(tr("assembly.standard_sizes_missing"));
    if response.clicked() {
        fastener.apply_standard_sizes();
    }
}

/// Name of a class, or of a material with its number.
fn class_text(class: StrengthClass) -> String {
    let name = class.designation();
    match class.number() {
        Some(number) => fill("material.entry", &[name, number]),
        None => name.to_string(),
    }
}

/// Tensile strength and proof stress that the choice brings along.
fn strengths(fastener: &Fastener) -> String {
    let class = fastener.strength;
    let d = fastener.diameter;
    let tensile = plain_number(strength::tensile_strength(class, d));
    let proof = plain_number(strength::proof_stress(class, d));
    fill("bolt.strength_values", &[&tensile, &proof])
}

/// The line of the bolt.
pub fn show(ui: &mut Ui, fastener: &mut Fastener) {
    ui.horizontal_wrapped(|ui| {
        label(ui, "bolt.size", "bolt.size_hint");
        input_fastener::size_choice(ui, fastener);
        label(ui, "bolt.kind", "bolt.kind_hint");
        let kinds = HeadKind::ALL;
        let kind = list_choice::pick(ui, "kind", KIND_WIDTH, fastener.head_kind, kinds, kind_text);
        if let Some(kind) = kind {
            set_kind(fastener, kind);
        }
        label(ui, "bolt.strength", "assembly.strength_hint");
        let classes = StrengthClass::ALL;
        let class = list_choice::pick(
            ui,
            "class",
            CLASS_WIDTH,
            fastener.strength,
            classes,
            class_text,
        );
        if let Some(class) = class {
            input_fastener::set_strength(fastener, class);
        }
        label(ui, "bolt.length", "bolt.length_hint");
        cells::number(ui, &mut fastener.bolt_length);
        ui.label("mm");
        standard_button(ui, fastener);
        cells::formula_line(ui, &strengths(fastener));
    });
}
