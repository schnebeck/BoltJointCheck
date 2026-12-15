// MCalc - crates/mcalc-app/src/ui/input_fasteners.rs
// The bolt of a pattern: its line and the details that open below it.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A pattern that defines its bolt shows the line of the bolt, below it
//! the remaining fields, which open on demand, and the findings of the
//! bolt. A pattern that uses a bolt from above shows nothing of it.

use eframe::egui::{self, Ui};
use mcalc_core::assembly::HeadKind;
use mcalc_core::bolt_share::owns;
use mcalc_core::data::embedding::{guide, Loading, Roughness};
use mcalc_core::fastener::Fastener;
use mcalc_core::model::{Body, Joint};
use mcalc_core::validate::{Issue, Section};

use super::input_fastener::EmbeddingGuide;
use super::{
    bolt_line, hint, input_counterbore, input_countersink, input_eccentric, input_fastener,
    input_fittings, input_issues, input_outer,
};
use crate::i18n::tr;
use crate::texts::size_name;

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

/// The findings of the fastener type with the name `name`.
fn own_findings<'a>(issues: &'a [Issue], name: &'a str) -> impl Iterator<Item = &'a Issue> {
    let own =
        move |issue: &&Issue| issue.kind.section() == Section::Fasteners && issue.subject == name;
    issues.iter().filter(own)
}

/// The fields of the type `index` beyond its line.
fn details(ui: &mut Ui, joint: &mut Joint, index: usize) {
    let limit = |body: Option<&Body>| body.map_or(0.0, |body| body.material.limit_pressure);
    let through = joint.assembly.has_nut();
    let limits = [limit(joint.bodies.last()), limit(joint.bodies.first())];
    let guides = embedding_guides(joint, &joint.fasteners[index]);
    let bolts = joint.bolts();
    let derived = mcalc_core::outer_diameter::derived_outer_diameters(joint);
    let outer: Vec<(String, Option<f64>)> = bolts
        .iter()
        .zip(&derived)
        .filter(|(bolt, _)| bolt.fastener == index)
        .map(|(bolt, value)| (bolt.name.clone(), *value))
        .collect();
    let eccentric = input_eccentric::View::of(joint, index);
    let fastener = &mut joint.fasteners[index];
    hint::keyed(ui, "input.fasteners_hint");
    bolt_line::pitch_and_seat(ui, fastener);
    input_fastener::show(ui, fastener, &guides);
    input_outer::show(ui, fastener, &outer);
    if fastener.head_kind == HeadKind::Countersunk {
        input_countersink::show(ui, fastener);
    } else {
        fastener.countersunk = None;
        input_counterbore::show(ui, fastener);
    }
    hint::keyed(ui, "input.fittings_hint");
    input_fittings::show(ui, fastener, through, limits);
    input_eccentric::show(ui, fastener, &eccentric);
}

/// The bolt of the pattern `pattern`, if the pattern defines it. `issues`
/// are the findings of the joint as the frame starts.
pub fn show(ui: &mut Ui, joint: &mut Joint, pattern: usize, issues: &[Issue]) {
    if !owns(joint, pattern) {
        return;
    }
    let index = joint.patterns[pattern].fastener;
    if index >= joint.fasteners.len() {
        return;
    }
    let size = joint.fasteners[index].diameter;
    let name = joint.fasteners[index].name.clone();
    // The bolts of all patterns hold the same fields; the index tells them apart.
    ui.push_id(("bolt", index), |ui| {
        ui.indent("bolt", |ui| {
            bolt_line::show(ui, &mut joint.fasteners[index]);
            egui::CollapsingHeader::new(tr("bolt.details"))
                .id_salt("details")
                .show(ui, |ui| details(ui, joint, index));
            for issue in own_findings(issues, &name) {
                input_issues::line(ui, issue);
            }
        });
    });
    follow_size(&mut joint.fasteners, index, size);
}
