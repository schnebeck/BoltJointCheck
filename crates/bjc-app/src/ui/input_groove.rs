// BoltJointCheck - crates/bjc-app/src/ui/input_groove.rs
// Inputs of the ring grooves: a switch per body and a table of sizes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A switch in the row of a body adds or removes the ring groove in its
//! upper face; the last body has no interface above and no switch. The
//! sizes of all grooves stand in a table of their own below the bodies. A
//! groove with an O-ring of the norm takes its sizes from the ring unless
//! it keeps its own; those cells are then shown and locked. The constant
//! force per length counts only without a ring force from the hardness.

use bjc_core::groove::Groove;
use bjc_core::model::{Body, Joint};
use bjc_core::oring::{ORing, RingForce};
use eframe::egui::{self, Ui};

use super::{canvas, cells, hint, input_oring};
use crate::i18n::tr;

/// The switch of the body row; `last` tells the last body of the stack.
pub fn switch(ui: &mut Ui, body: &mut Body, last: bool) {
    let mut on = body.groove.is_some();
    ui.add_enabled_ui(!last || on, |ui| {
        let response = ui.checkbox(&mut on, "");
        let response = response.on_hover_text(tr("input.groove_switch"));
        let response = response.on_disabled_hover_text(tr("input.groove_last"));
        if response.changed() {
            body.groove = on.then(|| Groove::standard(body));
        }
    });
}

fn row(ui: &mut Ui, index: usize, body: &mut Body) {
    let name = body.name.clone();
    let Some(groove) = body.groove.as_mut() else {
        return;
    };
    ui.horizontal(|ui| {
        canvas::body_swatch(ui, index);
        cells::formula(ui, &name);
    });
    let mut ringed = groove.ring.is_some();
    let switch = ui.checkbox(&mut ringed, "");
    if switch.on_hover_text(tr("input.groove_ring_hint")).changed() {
        groove.ring = ringed.then(ORing::new);
        groove.fit();
    }
    let own = groove.ring.is_none_or(|ring| ring.own_sizes);
    let constant = groove
        .ring
        .is_none_or(|ring| ring.force == RingForce::PerLength);
    ui.add_enabled_ui(own, |ui| cells::number(ui, &mut groove.diameter));
    ui.add_enabled_ui(own, |ui| cells::number(ui, &mut groove.width));
    ui.add_enabled_ui(own, |ui| cells::number(ui, &mut groove.depth));
    ui.add_enabled_ui(constant, |ui| cells::number(ui, &mut groove.force));
    ui.end_row();
}

/// The table of the grooves; nothing while no body has one.
pub fn show(ui: &mut Ui, joint: &mut Joint) {
    if joint.bodies.iter().all(|body| body.groove.is_none()) {
        return;
    }
    for groove in joint
        .bodies
        .iter_mut()
        .filter_map(|body| body.groove.as_mut())
    {
        groove.fit();
    }
    ui.add_space(6.0);
    let title = cells::formula_strong(ui, tr("input.groove"));
    hint::mark_after(ui, &title, "input.groove_hint");
    hint::text(ui, "input.groove_hint");
    egui::Grid::new("grooves").striped(true).show(ui, |ui| {
        let heads = [
            ("input.body", ""),
            ("input.groove_ring", "input.groove_ring_hint"),
            ("input.groove_diameter", "input.groove_diameter_hint"),
            ("input.groove_width", "input.groove_width_hint"),
            ("input.groove_depth", "input.groove_depth_hint"),
            ("input.groove_force", "input.groove_force_hint"),
        ];
        for (key, hint) in heads {
            let text = match (hint, key) {
                ("", _) | (_, "input.groove_ring") => tr(key).to_string(),
                (_, "input.groove_force") => cells::with_unit(tr(key), "N/mm"),
                _ => cells::with_unit(tr(key), "mm"),
            };
            let label = cells::formula_strong(ui, &text);
            if !hint.is_empty() {
                label.on_hover_text(tr(hint));
            }
        }
        ui.end_row();
        for (index, body) in joint.bodies.iter_mut().enumerate() {
            row(ui, index, body);
        }
    });
    input_oring::show(ui, joint);
}
