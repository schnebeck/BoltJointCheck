// BoltJointCheck - crates/bjc-app/src/ui/sizing_comparison.rs
// Comparison of a bolt variant with the present bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every check of the present bolts and of the chosen ones side by side,
//! headed by the sizes and the tightening that the bolts bring along.

use bjc_core::calc::single::verify_all;
use eframe::egui::{self, Ui};

use super::sizing_tables::{reserve_text, state_color, state_key};
use super::{cells, result_verdict};
use crate::glossary;
use crate::i18n::{fill, tr};
use crate::sizing::{Check, Variant};
use crate::texts::{cell_text, plain_number, with_unit};

/// Width that the names of the checks wrap to.
const NAME_WIDTH: f32 = 330.0;
const N_PER_KN: f64 = 1000.0;
const NMM_PER_NM: f64 = 1000.0;

/// Name and value of what the bolts of a variant bring along: length,
/// hole, nut, preload and tightening torque of the first type.
fn sizes(variant: &Variant) -> Vec<(String, String)> {
    let Some(joint) = &variant.joint else {
        return Vec::new();
    };
    let used = joint.used_fasteners();
    let Some(kind) = used.first().and_then(|index| joint.fasteners.get(*index)) else {
        return Vec::new();
    };
    let length = with_unit(tr("sizing.length"), "mm");
    let hole = with_unit(tr("assembly.hole_diameter"), "mm");
    let mut lines = vec![
        (length, plain_number(kind.bolt_length)),
        (hole, plain_number(kind.hole_diameter)),
    ];
    if joint.assembly.has_nut() {
        let class = kind.nut.class.designation().to_string();
        lines.push((tr("sym.nut_class").to_string(), class));
    }
    let found = verify_all(joint).unwrap_or_default();
    if let Some(first) = found.first() {
        let preload = (first.preload.permitted / N_PER_KN * 10.0).round() / 10.0;
        let torque = (first.preload.torque / NMM_PER_NM * 10.0).round() / 10.0;
        let names = ["sym.preload_permitted", "sym.torque"];
        lines.push((with_unit(tr(names[0]), "kN"), plain_number(preload)));
        lines.push((with_unit(tr(names[1]), "Nm"), plain_number(torque)));
    }
    lines
}

fn same(a: &Check, b: &Check) -> bool {
    a.step == b.step && a.quantity == b.quantity && a.subject == b.subject
}

/// Value and reserve of a check in the colour of its outcome.
fn check_cell(ui: &mut Ui, check: Option<&Check>) {
    let Some(check) = check else {
        ui.weak(tr("report.no_control"));
        return;
    };
    let text = match check.reserve {
        Some(share) => fill("sizing.value", &[&check.value, &reserve_text(share)]),
        None => check.value.clone(),
    };
    let color = result_verdict::color(ui.visuals(), &check.outcome);
    ui.colored_label(color.unwrap_or(ui.visuals().text_color()), text);
}

fn name_cell(ui: &mut Ui, text: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.set_max_width(NAME_WIDTH);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        cells::formula(ui, text)
    })
    .inner
}

/// One column of the comparison: what heads it and what it shows.
#[derive(Clone)]
pub(super) struct Side<'a> {
    pub name: String,
    pub variant: &'a Variant,
}

fn verdict_cell(ui: &mut Ui, variant: &Variant) {
    let color = state_color(ui, variant.state);
    ui.colored_label(color, tr(state_key(variant.state)));
}

/// The checks of both variants, each once.
fn paired<'a>(
    present: &'a [Check],
    chosen: &'a [Check],
) -> Vec<(Option<&'a Check>, Option<&'a Check>)> {
    let partner = |check: &Check| chosen.iter().find(|other| same(check, other));
    let mut pairs: Vec<_> = present.iter().map(|c| (Some(c), partner(c))).collect();
    let alone = |check: &&Check| !present.iter().any(|other| same(check, other));
    pairs.extend(chosen.iter().filter(alone).map(|check| (None, Some(check))));
    pairs
}

/// The lines on size, tightening and verdict above the checks.
fn heads(ui: &mut Ui, present: &Side, chosen: Option<&Side>) {
    ui.label("");
    cells::formula_strong(ui, &present.name);
    if let Some(chosen) = chosen {
        cells::formula_strong(ui, &chosen.name);
    }
    ui.end_row();
    name_cell(ui, tr("sizing.verdict"));
    verdict_cell(ui, present.variant);
    if let Some(chosen) = chosen {
        verdict_cell(ui, chosen.variant);
    }
    ui.end_row();
    let after = chosen.map(|side| sizes(side.variant)).unwrap_or_default();
    for (index, (name, value)) in sizes(present.variant).iter().enumerate() {
        name_cell(ui, name);
        ui.label(value);
        if let Some((_, value)) = after.get(index) {
            ui.label(value);
        }
        ui.end_row();
    }
}

/// The present joint and the chosen variant side by side; without a choice
/// the present one alone with `invitation` below it, so that the window
/// keeps its height.
pub(super) fn show(ui: &mut Ui, present: Option<Side>, chosen: Option<Side>, invitation: &str) {
    let Some(present) = present else {
        return;
    };
    let checks = chosen
        .as_ref()
        .map_or(&[][..], |other| &other.variant.checks);
    let grid = egui::Grid::new("sizing_comparison").striped(true);
    grid.show(ui, |ui| {
        heads(ui, &present, chosen.as_ref());
        for (own, other) in paired(&present.variant.checks, checks) {
            let Some(check) = own.or(other) else {
                continue;
            };
            let quantity = cell_text(&check.quantity, 0);
            let name = [&check.step, &quantity, &check.subject].map(|text| text.as_str());
            let name = name_cell(ui, name.join(" ").trim_end());
            let gloss = glossary::of_cell(&check.quantity);
            cells::explained(name, glossary::explanation(gloss));
            check_cell(ui, own);
            if chosen.is_some() {
                check_cell(ui, other);
            }
            ui.end_row();
        }
    });
    let warn = ui.visuals().warn_fg_color;
    match chosen {
        None => {
            ui.weak(invitation);
        }
        Some(Side { variant, .. }) if !variant.reason.is_empty() => {
            cells::formula_text(ui, &variant.reason, warn);
        }
        Some(_) => {}
    }
}
