// BoltJointCheck - crates/bjc-app/src/ui/input_assembly.rs
// Form lines of the input side and the form of the values of the whole joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::{Assembly, JointKind};
use eframe::egui::{self, Ui};

use super::input_group::{self, Usual};
use super::{cells, list_choice};
use crate::i18n::tr;
use crate::texts::joint_kind_text;

const CHOICE_WIDTH: f32 = 230.0;

/// One line of a form: name of the value, its field, its unit.
pub(super) fn row(ui: &mut Ui, key: &'static str, unit: &str, add_field: impl FnOnce(&mut Ui)) {
    cells::formula(ui, tr(key));
    add_field(ui);
    cells::formula(ui, unit);
    ui.end_row();
}

/// A form line whose name explains the value in a tooltip.
pub(super) fn hinted_row(
    ui: &mut Ui,
    key: &'static str,
    hint: &'static str,
    unit: &str,
    add_field: impl FnOnce(&mut Ui),
) {
    cells::formula(ui, tr(key)).on_hover_text(tr(hint));
    add_field(ui);
    cells::formula(ui, unit);
    ui.end_row();
}

/// A choice whose name explains it in a tooltip.
pub(super) fn hinted_choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    keys: [&'static str; 2],
    current: &mut T,
    options: &[T],
    text: fn(T) -> &'static str,
) {
    hinted_row(ui, keys[0], keys[1], "", |ui| {
        let all = options.iter().copied();
        if let Some(picked) = list_choice::pick(ui, keys[0], CHOICE_WIDTH, *current, all, text) {
            *current = picked;
        }
    });
}

pub(super) fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    key: &'static str,
    current: &mut T,
    options: &[T],
    text: fn(T) -> &'static str,
) {
    row(ui, key, "", |ui| {
        let all = options.iter().copied();
        if let Some(picked) = list_choice::pick(ui, key, CHOICE_WIDTH, *current, all, text) {
            *current = picked;
        }
    });
}

pub(super) fn coarse(ui: &mut Ui, key: &'static str, unit: &str, value: &mut f64) {
    row(ui, key, unit, |ui| cells::number(ui, value));
}

pub(super) fn fine(ui: &mut Ui, key: &'static str, value: &mut f64) {
    row(ui, key, "", |ui| cells::number(ui, value));
}

/// Whether one of the rare values departs from its preset.
fn departs(assembly: &Assembly) -> bool {
    let usual = Assembly::default();
    assembly.interfaces != usual.interfaces
        || assembly.bedding_height != usual.bedding_height
        || assembly.point_symmetric != usual.point_symmetric
        || assembly.tilt_edge != usual.tilt_edge
        || assembly.row_shear != usual.row_shear
}

/// Values that only few joints need.
fn seldom(ui: &mut Ui, assembly: &mut Assembly) {
    let keys = ["assembly.interfaces", "assembly.interfaces_hint"];
    hinted_row(ui, keys[0], keys[1], "", |ui| {
        cells::number(ui, &mut assembly.interfaces);
    });
    let keys = ["assembly.bedding_height", "assembly.bedding_height_hint"];
    hinted_row(ui, keys[0], keys[1], "mm", |ui| {
        cells::number(ui, &mut assembly.bedding_height);
    });
    if assembly.joint_kind == JointKind::Through {
        let keys = ["assembly.point_symmetric", "assembly.point_symmetric_hint"];
        hinted_row(ui, keys[0], keys[1], "", |ui| {
            let text = tr("assembly.point_symmetric_on");
            ui.checkbox(&mut assembly.point_symmetric, text);
        });
    }
    let keys = ["assembly.tilt_edge", "assembly.tilt_edge_hint"];
    hinted_row(ui, keys[0], keys[1], "", |ui| {
        ui.checkbox(&mut assembly.tilt_edge, tr("assembly.tilt_edge_on"));
    });
    let keys = ["assembly.row_shear", "assembly.row_shear_hint"];
    hinted_row(ui, keys[0], keys[1], "", |ui| {
        ui.checkbox(&mut assembly.row_shear, tr("assembly.row_shear_on"));
    });
}

pub fn show(ui: &mut Ui, assembly: &mut Assembly) {
    egui::Grid::new("assembly").striped(true).show(ui, |ui| {
        choice(
            ui,
            "assembly.joint_kind",
            &mut assembly.joint_kind,
            &JointKind::ALL,
            joint_kind_text,
        );
        let keys = ["assembly.friction_interface", "assembly.friction_hint"];
        hinted_row(ui, keys[0], keys[1], "", |ui| {
            cells::number(ui, &mut assembly.friction_interface);
        });
        let keys = ["assembly.slip_required", "assembly.slip_required_hint"];
        hinted_row(ui, keys[0], keys[1], "", |ui| {
            cells::number(ui, &mut assembly.slip_required);
        });
        let keys = ["assembly.load_ratio", "assembly.load_ratio_hint"];
        hinted_row(ui, keys[0], keys[1], "", |ui| {
            cells::number(ui, &mut assembly.load_ratio);
        });
    });
    let used = Usual::Seldom(departs(assembly));
    input_group::show(ui, "group.assembly", used, |ui| {
        egui::Grid::new("assembly_seldom")
            .striped(true)
            .show(ui, |ui| seldom(ui, assembly));
    });
}
