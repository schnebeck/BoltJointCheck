// BoltJointCheck - crates/bjc-app/src/ui/inputs.rs
// Input side of the window: the sections of the joint and the choice of calculations.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Response, Ui};

use bjc_core::calc::bedded_fit::row_fit;
use bjc_core::calc::single::resilience::clamp_length;
use bjc_core::calc::CalcKind;
use bjc_core::coverage::limits;
use bjc_core::model::Joint;
use bjc_core::validate::{validate, Section};

use super::{
    bedded_choice, bolt_places, hint, input_assembly, input_bodies, input_fem, input_hot_bodies,
    input_issues, input_loading, input_loads, input_materials, input_patterns, input_steps,
    method_choice, pattern_wizard, report_fields, sizing_window,
};
use crate::i18n::tr;
use crate::session::{Selection, Session};

/// Heading of a section that the user may fold away.
fn titled(
    ui: &mut Ui,
    key: &'static str,
    open: Option<bool>,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    let open = input_steps::wanted(ui, key).or(open);
    let shown = egui::CollapsingHeader::new(egui::RichText::new(tr(key)).heading())
        .id_salt(key)
        .default_open(true)
        .open(open)
        .show(ui, add_contents);
    input_steps::arrive(ui, key, &shown.header_response);
    shown.header_response
}

fn section(ui: &mut Ui, title: &'static str, add_contents: impl FnOnce(&mut Ui)) {
    titled(ui, title, None, add_contents);
    ui.add_space(6.0);
}

/// Section with an explanation, whose mark stands right after the title.
fn explained(ui: &mut Ui, title: &'static str, key: &'static str, add: impl FnOnce(&mut Ui)) {
    explained_open(ui, title, key, None, add);
}

/// Like `explained`; `open` forces the section open or closed in this frame.
fn explained_open(
    ui: &mut Ui,
    title: &'static str,
    key: &'static str,
    open: Option<bool>,
    add: impl FnOnce(&mut Ui),
) {
    let header = titled(ui, title, open, |ui| {
        hint::text(ui, key);
        add(ui);
    });
    hint::mark_after(ui, &header, key);
    ui.add_space(6.0);
}

/// The method of the load distribution is one choice; the bolt row model
/// sits beside it, and the verification follows as further calculation.
fn calculations(ui: &mut Ui, joint: &Joint, selections: &mut [Selection], fem: &mut bool) {
    method_choice::show(ui, &limits(joint), fem);
    for selection in selections.iter_mut() {
        if selection.kind == CalcKind::BeddedBeam {
            bedded_choice::show(ui, row_fit(joint), &mut selection.enabled);
        }
    }
    ui.add_space(4.0);
    ui.label(tr("calc.further"));
    for selection in selections {
        if selection.kind == CalcKind::SingleBolt {
            ui.checkbox(&mut selection.enabled, tr(selection.kind.key()));
        }
    }
}

/// The FE section stays closed while the FE calculation is not chosen and
/// opens once when it is chosen; in between the user opens and closes it.
fn fem_open(ui: &mut Ui, chosen: bool) -> Option<bool> {
    let id = egui::Id::unique("fem_section_chosen");
    let before = ui.data_mut(|data| data.get_temp::<bool>(id));
    ui.data_mut(|data| data.insert_temp(id, chosen));
    match (before, chosen) {
        (_, false) => Some(false),
        (Some(false), true) => Some(true),
        _ => None,
    }
}

/// Height h of the basic solid for the load introduction factor: the clamp
/// length of the first fastener type in use.
fn introduction_height(joint: &Joint) -> f64 {
    let first = joint.used_fasteners().first().copied().unwrap_or(0);
    let kind = joint.fasteners.get(first);
    kind.map_or(0.0, |kind| clamp_length(joint, kind))
}

pub fn show(ui: &mut Ui, session: &mut Session) {
    // The findings describe the input as the frame starts.
    let issues = validate(&session.joint);
    input_steps::show(ui, &issues);
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            report_fields::document(ui, session);
            let joint = &mut session.joint;
            explained(ui, "input.bodies", "input.body_hint", |ui| {
                input_bodies::show(ui, joint);
                input_issues::show(ui, &issues, Section::Bodies);
            });
            explained(ui, "input.materials", "input.material_hint", |ui| {
                input_materials::show(ui, &mut joint.bodies);
                input_hot_bodies::show(ui, joint);
            });
            explained(ui, "input.bolts", "input.bolt_hint", |ui| {
                input_patterns::show(ui, joint, &issues);
                pattern_wizard::show(ui, joint);
                sizing_window::show(ui, joint, session.fem.enabled);
                bolt_places::show(ui, &joint.bolts(), &joint.fasteners);
                input_issues::show(ui, &issues, Section::Bolts);
            });
            explained(ui, "input.assembly", "input.assembly_hint", |ui| {
                input_assembly::show(ui, &mut joint.assembly);
                input_issues::show(ui, &issues, Section::Assembly);
            });
            explained(ui, "input.loads", "input.load_hint", |ui| {
                input_loads::show(ui, &mut joint.loads);
                input_issues::show(ui, &issues, Section::Loads);
            });
            explained(ui, "input.loading", "input.loading_hint", |ui| {
                let height = introduction_height(joint);
                input_loading::show(ui, &mut joint.assembly, height);
                input_issues::show(ui, &issues, Section::Loading);
            });
            section(ui, "input.calcs", |ui| {
                calculations(ui, joint, &mut session.selections, &mut session.fem.enabled);
            });
            let chosen = session.fem.enabled;
            let open = fem_open(ui, chosen);
            ui.add_enabled_ui(chosen, |ui| {
                explained_open(ui, "input.fem", "fem.hint", open, |ui| {
                    input_fem::show(ui, joint);
                    input_issues::show(ui, &issues, Section::Fem);
                });
            });
        });
}
