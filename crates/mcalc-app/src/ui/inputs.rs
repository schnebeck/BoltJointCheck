// MCalc - crates/mcalc-app/src/ui/inputs.rs
// Input side of the window: the sections of the joint and the choice of calculations.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Ui};

use mcalc_core::calc::bedded_fit::row_fit;
use mcalc_core::calc::single::resilience::clamp_length;
use mcalc_core::calc::CalcKind;
use mcalc_core::coverage::limits;
use mcalc_core::model::Joint;
use mcalc_core::validate::{validate, Section};

use super::{
    bedded_choice, bolt_places, input_assembly, input_bodies, input_fasteners, input_fem,
    input_issues, input_loading, input_loads, input_materials, input_patterns, method_choice,
    pattern_wizard,
};
use crate::i18n::tr;
use crate::session::{Selection, Session};

/// A section that also opens while `asked` is set.
fn section_on_demand(
    ui: &mut Ui,
    title: &'static str,
    asked: bool,
    add_contents: impl FnOnce(&mut Ui),
) {
    egui::CollapsingHeader::new(egui::RichText::new(title).heading())
        .default_open(true)
        .open(asked.then_some(true))
        .show(ui, add_contents);
    ui.add_space(6.0);
}

fn section(ui: &mut Ui, title: &'static str, add_contents: impl FnOnce(&mut Ui)) {
    section_on_demand(ui, title, false, add_contents);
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

/// Height h of the basic solid for the load introduction factor: the clamp
/// length of the first fastener type in use.
fn introduction_height(joint: &Joint) -> f64 {
    let first = joint.used_fasteners().first().copied().unwrap_or(0);
    let kind = joint.fasteners.get(first);
    kind.map_or(0.0, |kind| clamp_length(joint, kind))
}

pub fn show(ui: &mut Ui, session: &mut Session) {
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let joint = &mut session.joint;
            // The findings describe the input as the frame starts.
            let issues = validate(joint);
            section(ui, tr("input.bodies"), |ui| {
                input_bodies::show(ui, joint);
                input_issues::show(ui, &issues, Section::Bodies);
            });
            section(ui, tr("input.materials"), |ui| {
                input_materials::show(ui, &mut joint.bodies);
            });
            section(ui, tr("input.bolts"), |ui| {
                input_patterns::show(ui, joint);
                pattern_wizard::show(ui, &joint.bodies, &joint.fasteners, &mut joint.patterns);
                bolt_places::show(ui, &joint.bolts(), &joint.fasteners);
                input_issues::show(ui, &issues, Section::Bolts);
            });
            section(ui, tr("input.loads"), |ui| {
                input_loads::show(ui, &mut joint.loads);
                input_issues::show(ui, &issues, Section::Loads);
            });
            section(ui, tr("input.assembly"), |ui| {
                input_assembly::show(ui, &mut joint.assembly);
            });
            let asked = input_fasteners::revealed(ui.ctx()).is_some();
            section_on_demand(ui, tr("input.fasteners"), asked, |ui| {
                input_fasteners::show(ui, joint, &issues);
            });
            section(ui, tr("input.loading"), |ui| {
                let height = introduction_height(joint);
                input_loading::show(ui, &mut joint.assembly, height);
            });
            section(ui, tr("input.fem"), |ui| {
                input_fem::show(ui, joint);
                input_issues::show(ui, &issues, Section::Fem);
            });
            section(ui, tr("input.calcs"), |ui| {
                calculations(ui, joint, &mut session.selections, &mut session.fem.enabled);
            });
        });
}
