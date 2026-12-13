// MCalc - crates/mcalc-app/src/ui/input_fasteners.rs
// Section of the fastener types: one form per type, copies and removal.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Ui};
use mcalc_core::assembly::HeadKind;
use mcalc_core::data::embedding::{guide, Loading, Roughness};
use mcalc_core::fastener::Fastener;
use mcalc_core::model::{Body, Joint};
use mcalc_core::validate::{Issue, Section};

use super::input_fastener::EmbeddingGuide;
use super::{
    cells, input_counterbore, input_countersink, input_eccentric, input_fastener, input_fittings,
    input_issues, input_outer,
};
use crate::i18n::{fill, tr};
use crate::texts::{size_name, thread_name};

/// What the form of a type needs from the rest of the joint.
struct Around {
    /// The joint has nuts.
    through: bool,
    /// Limiting surface pressures of the bodies under the head and the nut.
    limits: [f64; 2],
    /// The last type of a joint stays.
    removable: bool,
}

enum Action {
    Keep,
    Copy,
    Remove,
}

fn revealed_slot() -> egui::Id {
    egui::Id::unique("revealed_fastener")
}

/// Asks for the form of the type `index`: the section opens it and brings
/// it into view with its next frame.
pub fn reveal(context: &egui::Context, index: usize) {
    context.data_mut(|data| data.insert_temp(revealed_slot(), index));
}

/// The type whose form is asked for.
pub fn revealed(context: &egui::Context) -> Option<usize> {
    context.data(|data| data.get_temp(revealed_slot()))
}

/// A type that is named after its size takes the name of the size it
/// changes to, unless another type has that name.
fn follow_size(fasteners: &mut [Fastener], index: usize, before: f64) {
    let after = fasteners[index].diameter;
    if after == before || fasteners[index].name != size_name(before) {
        return;
    }
    let name = size_name(after);
    if fasteners.iter().all(|kind| kind.name != name) {
        fasteners[index].name = name;
    }
}

/// Guide values of VDI 2230 Blatt 1, Table 5, for the surfaces at a bolting
/// point of the type.
fn embedding_guides(joint: &Joint, fastener: &Fastener) -> Vec<EmbeddingGuide> {
    let mut guides = Vec::new();
    for roughness in Roughness::ALL {
        for loading in Loading::ALL {
            guides.push(EmbeddingGuide {
                roughness,
                loading,
                amount: guide(joint, fastener, roughness, loading),
            });
        }
    }
    guides
}

/// Head line of a type: its name, its thread and the number of its bolts.
fn title(fastener: &Fastener, bolts: usize) -> String {
    let thread = thread_name(fastener.diameter, fastener.pitch);
    let count = bolts.to_string();
    fill("fastener.title", &[&fastener.name, &thread, &count])
}

/// Name of the type and the buttons that copy and remove it.
fn commands(ui: &mut Ui, fastener: &mut Fastener, removable: bool) -> Action {
    let mut action = Action::Keep;
    ui.horizontal(|ui| {
        cells::formula(ui, tr("input.name"));
        cells::name(ui, &mut fastener.name);
        let copy = ui.button(tr("fastener.copy"));
        if copy.on_hover_text(tr("fastener.copy_hint")).clicked() {
            action = Action::Copy;
        }
        let remove = ui
            .add_enabled(removable, egui::Button::new(tr("fastener.remove")))
            .on_hover_text(tr("fastener.remove_hint"))
            .on_disabled_hover_text(tr("fastener.remove_last"));
        if remove.clicked() {
            action = Action::Remove;
        }
    });
    action
}

/// The findings of the fastener type with the name `name`.
fn findings(ui: &mut Ui, issues: &[Issue], name: &str) {
    let own = |issue: &&Issue| issue.kind.section() == Section::Fasteners && issue.subject == name;
    for issue in issues.iter().filter(own) {
        input_issues::line(ui, issue);
    }
}

/// `issues` are the findings of the joint as the frame starts.
pub fn show(ui: &mut Ui, joint: &mut Joint, issues: &[Issue]) {
    cells::formula_weak(ui, tr("input.fasteners_hint"));
    cells::formula_weak(ui, tr("input.fittings_hint"));
    let limit = |body: Option<&Body>| body.map_or(0.0, |body| body.material.limit_pressure);
    let around = Around {
        through: joint.assembly.has_nut(),
        limits: [limit(joint.bodies.last()), limit(joint.bodies.first())],
        removable: joint.fasteners.len() > 1,
    };
    let bolts = joint.bolts();
    let derived = mcalc_core::outer_diameter::derived_outer_diameters(joint);
    let asked = revealed(ui.ctx());
    ui.data_mut(|data| data.remove_temp::<usize>(revealed_slot()));
    let mut wanted = None;
    for index in 0..joint.fasteners.len() {
        let guides = embedding_guides(joint, &joint.fasteners[index]);
        let count = bolts.iter().filter(|bolt| bolt.fastener == index).count();
        let of_kind = bolts
            .iter()
            .zip(&derived)
            .filter(|(bolt, _)| bolt.fastener == index);
        let outer: Vec<(String, Option<f64>)> = of_kind
            .map(|(bolt, value)| (bolt.name.clone(), *value))
            .collect();
        let eccentric = input_eccentric::View::of(joint, index);
        let fastener = &mut joint.fasteners[index];
        let size = fastener.diameter;
        let shown = (asked == Some(index)).then_some(true);
        // The forms of all types hold the same fields; the index tells them apart.
        ui.push_id(("fastener", index), |ui| {
            let form = egui::CollapsingHeader::new(title(fastener, count))
                .id_salt("form")
                .default_open(true)
                .open(shown)
                .show(ui, |ui| {
                    match commands(ui, fastener, around.removable) {
                        Action::Keep => {}
                        action => wanted = Some((index, action)),
                    }
                    input_fastener::show(ui, fastener, &guides);
                    input_outer::show(ui, fastener, &outer);
                    if fastener.head_kind == HeadKind::Countersunk {
                        input_countersink::show(ui, fastener);
                    } else {
                        fastener.countersunk = None;
                        input_counterbore::show(ui, fastener);
                    }
                    input_fittings::show(ui, fastener, around.through, around.limits);
                    input_eccentric::show(ui, fastener, &eccentric);
                    findings(ui, issues, &fastener.name);
                });
            if shown.is_some() {
                form.header_response.scroll_to_me(Some(egui::Align::TOP));
            }
        });
        follow_size(&mut joint.fasteners, index, size);
    }
    match wanted {
        Some((index, Action::Copy)) => {
            joint.copy_fastener(index);
        }
        Some((index, Action::Remove)) => {
            joint.remove_fastener(index);
        }
        _ => {}
    }
}
