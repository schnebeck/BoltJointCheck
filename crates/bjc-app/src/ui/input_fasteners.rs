// BoltJointCheck - crates/bjc-app/src/ui/input_fasteners.rs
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

use bjc_core::assembly::HeadKind;
use bjc_core::bolt_share::owns;
use bjc_core::data::embedding::{guide, Loading, Roughness};
use bjc_core::fastener::Fastener;
use bjc_core::model::{Body, Joint};
use bjc_core::validate::{Issue, Section};
use eframe::egui::{self, Rect, Ui};

use super::input_group::Usual;
use super::input_tightening::EmbeddingGuide;
use super::{
    bolt_line, hint, input_counterbore, input_countersink, input_eccentric, input_fastener,
    input_fittings, input_group, input_issues, input_outer, input_tightening,
};
use crate::i18n::tr;
use crate::texts::size_name;

/// Room inside the frame of a bolt.
const CARD_MARGIN: f32 = 6.0;
/// Room between the row and the card, bridged by the stem.
const STEM_GAP: f32 = 6.0;
const STEM_WIDTH: f32 = 1.5;
/// How far the frame of a bolt reaches beyond the right edge of its box.
const CARD_OVERHANG: f32 = 8.0;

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
    let derived = bjc_core::outer_diameter::derived_outer_diameters(joint);
    let outer: Vec<(String, Option<f64>)> = bolts
        .iter()
        .zip(&derived)
        .filter(|(bolt, _)| bolt.fastener == index)
        .map(|(bolt, value)| (bolt.name.clone(), *value))
        .collect();
    let eccentric = input_eccentric::View::of(joint, index);
    let fastener = &mut joint.fasteners[index];
    hint::text(ui, "input.fasteners_hint");
    input_group::show(ui, "group.tightening", Usual::Always, |ui| {
        input_tightening::show(ui, fastener, &guides);
    });
    input_group::show(ui, "group.sizes", Usual::Always, |ui| {
        input_fastener::dimensions(ui, fastener);
        input_outer::show(ui, fastener, &outer);
        if fastener.head_kind == HeadKind::Countersunk {
            input_countersink::show(ui, fastener);
        } else {
            fastener.countersunk = None;
            input_counterbore::show(ui, fastener);
        }
    });
    input_group::show(ui, "input.fittings", Usual::Always, |ui| {
        input_fittings::show(ui, fastener, through, limits);
    });
    input_fastener::temperature(ui, fastener);
    let off_centre = Usual::Seldom(fastener.eccentric.is_some());
    input_group::show(ui, "group.eccentric", off_centre, |ui| {
        input_eccentric::show(ui, fastener, &eccentric);
    });
    input_fastener::special(ui, fastener);
}

/// Colour of the edge of a bolt card and of its stem: the colour of a
/// selection, so that card and box read as one.
fn card_line(ui: &Ui) -> egui::Color32 {
    ui.visuals().selection.bg_fill
}

/// The frame of a bolt: an outlined card on a faint ground.
fn card_frame(ui: &Ui) -> egui::Frame {
    let visuals = ui.visuals();
    egui::Frame::group(ui.style())
        .fill(visuals.faint_bg_color)
        .stroke((1.0, card_line(ui)))
        .inner_margin(CARD_MARGIN)
}

/// The stem from the bottom of the box at `place` down to the top edge of
/// the card.
fn stem(ui: &Ui, place: Rect, card: Rect) {
    if !place.is_positive() {
        return;
    }
    let x = place.center().x;
    let color = card_line(ui);
    let points = [egui::pos2(x, place.bottom()), egui::pos2(x, card.top())];
    ui.painter()
        .line_segment(points, egui::Stroke::new(STEM_WIDTH, color));
}

/// The bolt of the pattern `pattern`, if the pattern defines it. `issues`
/// are the findings of the joint as the frame starts. The frame of the bolt
/// reaches to the box at `place` that defines it, and a stem joins them.
pub fn show(ui: &mut Ui, joint: &mut Joint, pattern: usize, issues: &[Issue], place: Rect) {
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
            ui.add_space(STEM_GAP);
            let card = card_frame(ui).show(ui, |ui| {
                ui.set_min_width(place.right() + CARD_OVERHANG - ui.max_rect().left());
                bolt_line::show(ui, &mut joint.fasteners[index]);
                let shown = egui::CollapsingHeader::new(tr("bolt.details"))
                    .id_salt("details")
                    .show(ui, |ui| details(ui, joint, index));
                hint::mark_after(ui, &shown.header_response, "input.fasteners_hint");
                for issue in own_findings(issues, &name) {
                    input_issues::line(ui, issue);
                }
            });
            stem(ui, place, card.response.rect);
        });
    });
    follow_size(&mut joint.fasteners, index, size);
}
