// MCalc - crates/mcalc-app/src/ui/pattern_form.rs
// Fields of the pattern wizard: layout, place, counts, spacings and type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Ui};
use mcalc_core::fastener::Fastener;
use mcalc_core::model::{Layout, LayoutKind, Pattern};
use mcalc_core::pattern::COUNT_LIMIT;

use super::input_patterns::switched;
use super::{cells, type_choice};
use crate::i18n::tr;
use crate::texts::layout_name;

const UNIT_LENGTH: &str = "mm";
/// Salt of the choice of the fastener type; no table row has this index.
const CHOICE_SALT: usize = usize::MAX;

fn row(ui: &mut Ui, key: &'static str, unit: &str, add_field: impl FnOnce(&mut Ui)) {
    cells::formula(ui, tr(key));
    add_field(ui);
    ui.label(unit);
    ui.end_row();
}

fn length(ui: &mut Ui, key: &'static str, value: &mut f64) {
    row(ui, key, UNIT_LENGTH, |ui| cells::number(ui, value));
}

fn angle(ui: &mut Ui, key: &'static str, value: &mut f64) {
    row(ui, key, tr("unit.degree"), |ui| cells::number(ui, value));
}

fn whole(ui: &mut Ui, key: &'static str, value: &mut usize) {
    row(ui, key, "", |ui| cells::count(ui, value, COUNT_LIMIT));
}

/// The fields of the layout, each with the name it has in this layout.
fn fields(ui: &mut Ui, pattern: &mut Pattern) {
    let place = match pattern.layout {
        Layout::Single => ["wizard.axis_x", "wizard.axis_z"],
        Layout::Circle { .. } => ["wizard.center_x", "wizard.center_z"],
        Layout::Line { .. } | Layout::Grid { .. } => ["wizard.first_x", "wizard.first_z"],
    };
    length(ui, place[0], &mut pattern.x);
    length(ui, place[1], &mut pattern.z);
    match &mut pattern.layout {
        Layout::Single => {}
        Layout::Line {
            count,
            spacing,
            angle: direction,
        } => {
            whole(ui, "wizard.count", count);
            length(ui, "wizard.spacing", spacing);
            angle(ui, "wizard.direction", direction);
        }
        Layout::Grid {
            count_x,
            count_z,
            spacing_x,
            spacing_z,
        } => {
            whole(ui, "wizard.count_x", count_x);
            length(ui, "wizard.spacing_x", spacing_x);
            whole(ui, "wizard.count_z", count_z);
            length(ui, "wizard.spacing_z", spacing_z);
        }
        Layout::Circle {
            count,
            diameter,
            angle: first,
        } => {
            whole(ui, "wizard.count", count);
            length(ui, "wizard.diameter", diameter);
            angle(ui, "wizard.first_angle", first);
        }
    }
}

/// The choice of the layout and the fields of the pattern.
pub fn show(ui: &mut Ui, pattern: &mut Pattern, fasteners: &[Fastener]) {
    ui.horizontal(|ui| {
        let current = pattern.layout.kind();
        for kind in LayoutKind::ALL {
            let chosen = kind == current;
            if ui.selectable_label(chosen, layout_name(kind)).clicked() && !chosen {
                pattern.layout = switched(pattern.layout, kind);
            }
        }
    });
    ui.add_space(4.0);
    egui::Grid::new("wizard_fields").show(ui, |ui| {
        row(ui, "input.name", "", |ui| {
            cells::name(ui, &mut pattern.name)
        });
        fields(ui, pattern);
        row(ui, "input.fastener", "", |ui| {
            let chosen = &mut pattern.fastener;
            let width = type_choice::WIDTH;
            type_choice::show(ui, CHOICE_SALT, width, chosen, fasteners, false);
        });
    });
}
