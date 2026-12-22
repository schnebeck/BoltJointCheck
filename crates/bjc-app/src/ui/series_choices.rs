// BoltJointCheck - crates/bjc-app/src/ui/series_choices.rs
// Choices of a series: the value, its range and what follows it.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fem::MeshLevel;
use bjc_core::model::Joint;
use bjc_core::series::range::Range;
use bjc_core::series::{adjustable_bolts, Follow, Kind, Quantity};
use eframe::egui::{Checkbox, Ui};

use super::number_field::{self, Digits};
use super::{list_choice, series_window::Choice};
use crate::i18n::{fill, tr};
use crate::series::words;

const KIND_WIDTH: f32 = 250.0;
const PLACE_WIDTH: f32 = 150.0;
const MESH_WIDTH: f32 = 80.0;

/// The value that the window starts with: the thickness of the body that
/// the heads bear on, or the first value that the joint has.
pub(super) fn first(joint: &Joint) -> Option<Quantity> {
    let quantity = |kind: Kind| {
        let index = *kind.places(joint).last()?;
        Some(Quantity { kind, index })
    };
    Kind::ALL.into_iter().find_map(quantity)
}

/// The changed value and its place.
fn quantity(ui: &mut Ui, joint: &Joint, choice: &mut Choice) {
    let mut own = choice.quantity;
    ui.horizontal(|ui| {
        ui.label(tr("series.change"));
        let present = |kind: &Kind| !kind.places(joint).is_empty();
        let kinds = Kind::ALL.into_iter().filter(present);
        let id = "series_kind";
        if let Some(kind) = list_choice::pick(ui, id, KIND_WIDTH, own.kind, kinds, words::kind) {
            let places = kind.places(joint);
            let index = match places.contains(&own.index) {
                true => own.index,
                false => places.first().copied().unwrap_or(0),
            };
            own = Quantity { kind, index };
        }
        let name = |index: usize| {
            let kind = own.kind;
            words::place(joint, Quantity { kind, index }).unwrap_or_default()
        };
        if words::place(joint, own).is_some() {
            let places = own.kind.places(joint);
            let id = "series_place";
            if let Some(index) = list_choice::pick(ui, id, PLACE_WIDTH, own.index, places, name) {
                own.index = index;
            }
        }
        if let Some(value) = own.value(joint) {
            let text = words::value(value, words::unit(own.kind));
            ui.label(fill("series.present", &[&text]));
        }
    });
    if own != choice.quantity {
        choice.quantity = own;
        let present = own.value(joint).unwrap_or(1.0);
        choice.range = Range::around(own.kind, present);
    }
}

fn range(ui: &mut Ui, choice: &mut Choice) {
    let kind = choice.quantity.kind;
    let digits = match kind.whole() {
        true => Digits::Whole,
        false => Digits::Decimal,
    };
    ui.horizontal(|ui| {
        let own = &mut choice.range;
        ui.label(tr("series.range"));
        number_field::show(ui, &mut own.from, digits);
        ui.label(tr("series.to"));
        number_field::show(ui, &mut own.to, digits);
        ui.label(words::unit(kind));
        ui.separator();
        ui.label(tr("series.step"));
        number_field::show(ui, &mut own.step, digits);
        ui.label(words::unit(kind));
        ui.separator();
        match own.values(kind) {
            Ok(values) => {
                ui.label(fill("series.count", &[&values.len().to_string()]));
            }
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, words::range_error(error));
            }
        }
    });
}

/// What follows the changed value; only what it can move is on offer.
fn follow(ui: &mut Ui, joint: &Joint, choice: &mut Choice) {
    let Quantity { kind, index } = choice.quantity;
    let own: &mut Follow = &mut choice.follow;
    if kind == Kind::Thickness {
        ui.horizontal(|ui| {
            let bolts = Checkbox::new(&mut own.bolt_length, tr("series.bolt_length"));
            let bolts = ui.add_enabled(adjustable_bolts(joint), bolts);
            let bolts = bolts.on_hover_text(tr("series.bolt_length_hint"));
            bolts.on_disabled_hover_text(tr("series.bolt_length_fixed"));
            ui.checkbox(&mut own.load_points, tr("series.load_points"))
                .on_hover_text(tr("series.load_points_hint"));
        });
    } else if kind.grows_layout(joint, index) {
        ui.checkbox(&mut own.middle, tr("series.middle"))
            .on_hover_text(tr("series.middle_hint"));
    } else {
        // An empty line keeps the fields in their place.
        ui.add_space(ui.spacing().interact_size.y);
    }
}

fn mesh_text(mesh: MeshLevel) -> &'static str {
    match mesh {
        MeshLevel::Coarse => tr("fem.mesh_coarse"),
        MeshLevel::Fine => tr("fem.mesh_fine"),
    }
}

fn elements(ui: &mut Ui, choice: &mut Choice) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut choice.fem, tr("series.fem"))
            .on_hover_text(tr("series.fem_hint"));
        ui.add_enabled_ui(choice.fem, |ui| {
            ui.label(tr("series.mesh"));
            let levels = [MeshLevel::Coarse, MeshLevel::Fine];
            let id = "series_mesh";
            let picked = list_choice::pick(ui, id, MESH_WIDTH, choice.mesh, levels, mesh_text);
            choice.mesh = picked.unwrap_or(choice.mesh);
        });
    });
}

pub(super) fn show(ui: &mut Ui, joint: &Joint, choice: &mut Choice) {
    quantity(ui, joint, choice);
    range(ui, choice);
    follow(ui, joint, choice);
    elements(ui, choice);
}
