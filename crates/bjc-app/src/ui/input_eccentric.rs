// BoltJointCheck - crates/bjc-app/src/ui/input_eccentric.rs
// Input of the eccentric clamping and loading of a fastener type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Four distances describe the bolting point, all measured from the bolt
//! axis: to the line of the load, to the edge of the interface on the side
//! of the load and on the other side, and the breadth across. A working
//! moment M_B may act beside the axial load. Where the
//! joint gives a value, the form shows it and offers an own value instead;
//! elsewhere the field starts with a value of the size of D_A. The values
//! of the guideline that follow from them are shown and can be replaced
//! one by one.

use bjc_core::calc::single::eccentric_layout::{found, layout, Found, Layout};
use bjc_core::eccentric::Eccentric;
use bjc_core::fastener::Fastener;
use bjc_core::model::Joint;
use eframe::egui::{self, Ui};

use super::{cells, eccentric_sketch, hint};
use crate::i18n::tr;
use crate::texts::plain_number;

/// Derived values from here on show no decimals.
const WHOLE_FROM: f64 = 1000.0;
const UNIT_LENGTH: &str = "mm";
const NMM_PER_NM: f64 = 1000.0;

/// What the form shows beside the inputs: the values that the joint gives
/// and the values of the guideline that follow.
pub struct View {
    found: Found,
    layout: Option<Layout>,
}

impl View {
    /// The view of the fastener type `kind` of `joint`.
    pub fn of(joint: &Joint, kind: usize) -> View {
        let values = joint.fasteners[kind].eccentric.unwrap_or_default();
        View {
            found: found(joint, kind, &values),
            layout: layout(joint, kind, &values).ok(),
        }
    }
}

/// Label of a row with its explanation while the pointer rests on it.
fn label(ui: &mut Ui, key: &'static str, hint: &'static str) {
    let shown = cells::formula(ui, tr(key));
    cells::explained(shown, Some(tr(hint)));
}

/// Row of a value that the joint may give: with `found` the value is shown
/// and a check box switches to an own value; without it the field is
/// always open and starts with `start`.
fn optional(
    ui: &mut Ui,
    keys: [&'static str; 2],
    value: &mut Option<f64>,
    found: Option<f64>,
    start: f64,
) {
    label(ui, keys[0], keys[1]);
    ui.horizontal(|ui| match found {
        Some(found) => {
            let mut own = value.is_some();
            if let Some(value) = value {
                cells::number(ui, value);
            } else {
                ui.label(plain_number(found));
            }
            let check = ui.checkbox(&mut own, tr("eccentric.own"));
            let check = check.on_hover_text(tr("eccentric.own_hint"));
            if check.changed() {
                *value = own.then_some(found);
            }
        }
        None => cells::number(ui, value.get_or_insert(start)),
    });
    cells::formula(ui, UNIT_LENGTH);
    ui.end_row();
}

/// Side of the load on a bolt circle, where the joint does not show it.
fn side(ui: &mut Ui, values: &mut Eccentric) {
    label(ui, "eccentric.side", "eccentric.side_hint");
    ui.horizontal(|ui| {
        ui.radio_value(&mut values.load_outside, false, tr("eccentric.inside"));
        ui.radio_value(&mut values.load_outside, true, tr("eccentric.outside"));
    });
    ui.label("");
    ui.end_row();
}

fn distances(ui: &mut Ui, values: &mut Eccentric, view: &View, size: f64) {
    let found = &view.found;
    let edges = found.edges.map_or([None, None], |edges| edges.map(Some));
    let keys = ["eccentric.load", "eccentric.load_hint"];
    optional(
        ui,
        keys,
        &mut values.load_distance,
        found.load_distance,
        size / 2.0,
    );
    if found.edges.is_some() && found.load_outside.is_none() {
        side(ui, values);
    }
    let keys = ["eccentric.edge_load", "eccentric.edge_load_hint"];
    optional(ui, keys, &mut values.edge_load, edges[0], size / 2.0);
    let keys = ["eccentric.edge_far", "eccentric.edge_far_hint"];
    optional(ui, keys, &mut values.edge_far, edges[1], size / 2.0);
    let keys = ["eccentric.breadth", "eccentric.breadth_hint"];
    optional(ui, keys, &mut values.breadth, found.breadth, size);
    moment(ui, values);
}

/// Working moment M_B, stored in N mm and shown in N m; zero for none.
fn moment(ui: &mut Ui, values: &mut Eccentric) {
    label(ui, "eccentric.moment", "eccentric.moment_hint");
    let mut moment = values.working_moment();
    cells::scaled_number(ui, &mut moment, NMM_PER_NM);
    values.moment = (moment != 0.0).then_some(moment);
    cells::formula(ui, "Nm");
    ui.end_row();
}

/// A value of the guideline as it follows, or the own value instead.
pub(super) fn guideline(
    ui: &mut Ui,
    keys: [&'static str; 2],
    value: &mut Option<f64>,
    follows: Option<f64>,
    unit: &str,
) {
    label(ui, keys[0], keys[1]);
    ui.horizontal(|ui| {
        let mut own = value.is_some();
        match value {
            Some(value) => cells::number(ui, value),
            None => {
                ui.label(follows.map_or("-".to_string(), derived_text));
            }
        }
        let check = ui.checkbox(&mut own, tr("eccentric.own"));
        if check.on_hover_text(tr("eccentric.own_hint")).changed() {
            *value = own.then(|| follows.unwrap_or(0.0));
        }
    });
    cells::formula(ui, unit);
    ui.end_row();
}

/// A derived value; a large one as a whole number.
pub(super) fn derived_text(value: f64) -> String {
    if value.abs() >= WHOLE_FROM {
        plain_number(value.round())
    } else {
        plain_number(value)
    }
}

/// A value of the guideline that follows and cannot be replaced.
fn follows(ui: &mut Ui, keys: [&'static str; 2], value: Option<f64>) {
    label(ui, keys[0], keys[1]);
    ui.label(value.map_or("-".to_string(), derived_text));
    cells::formula(ui, UNIT_LENGTH);
    ui.end_row();
}

fn guideline_values(ui: &mut Ui, values: &mut Eccentric, view: &View) {
    let layout = view.layout;
    let pick = |take: fn(&Layout) -> f64| layout.as_ref().map(take);
    egui::Grid::new("eccentric_guideline")
        .striped(true)
        .show(ui, |ui| {
            let keys = ["eccentric.offset", "eccentric.offset_hint"];
            let offset = pick(|layout| layout.offset);
            guideline(ui, keys, &mut values.offset, offset, UNIT_LENGTH);
            follows(
                ui,
                ["eccentric.lever", "eccentric.lever_hint"],
                pick(|layout| layout.lever),
            );
            follows(
                ui,
                ["eccentric.edge", "eccentric.edge_hint"],
                pick(|layout| layout.edge),
            );
            follows(
                ui,
                ["eccentric.width", "eccentric.width_hint"],
                pick(|layout| layout.width),
            );
            let keys = ["eccentric.area", "eccentric.area_hint"];
            guideline(
                ui,
                keys,
                &mut values.area,
                pick(|layout| layout.area),
                "mm^2",
            );
            let keys = ["eccentric.inertia", "eccentric.inertia_hint"];
            let inertia = pick(|layout| layout.inertia);
            guideline(ui, keys, &mut values.inertia, inertia, "mm^4");
        });
}

/// The section of the type `fastener`; `view` holds what the joint gives.
pub fn show(ui: &mut Ui, fastener: &mut Fastener, view: &View) {
    let mut on = fastener.eccentric.is_some();
    let check = ui.checkbox(&mut on, tr("eccentric.switch"));
    let check = check.on_hover_text(tr("eccentric.switch_hint"));
    if check.changed() {
        fastener.eccentric = on.then(Eccentric::default);
    }
    let size = fastener.outer_diameter;
    let hole = fastener.hole_diameter;
    let Some(values) = &mut fastener.eccentric else {
        return;
    };
    hint::mark_after(ui, &check, "eccentric.intro");
    ui.indent("eccentric", |ui| {
        hint::text(ui, "eccentric.intro");
        eccentric_sketch::show(ui, values, view.found, hole);
        egui::Grid::new("eccentric").striped(true).show(ui, |ui| {
            distances(ui, values, view, size);
        });
        let guideline = egui::CollapsingHeader::new(tr("eccentric.guideline"))
            .id_salt("eccentric_guideline_head")
            .show(ui, |ui| {
                hint::text(ui, "eccentric.guideline_intro");
                guideline_values(ui, values, view);
            });
        hint::mark_after(ui, &guideline.header_response, "eccentric.guideline_intro");
    });
}
