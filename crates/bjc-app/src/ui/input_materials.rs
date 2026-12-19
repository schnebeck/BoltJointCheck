// BoltJointCheck - crates/bjc-app/src/ui/input_materials.rs
// Input table of the materials of the bodies.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::data::materials;
use bjc_core::material::Material;
use bjc_core::model::{Body, ROOM_TEMPERATURE};
use eframe::egui::{self, Ui};

use super::input_eccentric::guideline;
use super::{canvas, cells, list_choice};
use crate::i18n::{fill, tr};

const LIST_HEIGHT: f32 = 320.0;
const UNIT_STRESS: &str = "MPa";

/// Menu that takes the values of another body or of the table of materials.
fn take_menu(ui: &mut Ui, others: &[(String, Material)]) -> Option<Material> {
    let mut taken = None;
    ui.menu_button(tr("material.take"), |ui| {
        for (name, material) in others {
            if ui
                .button(fill("material.like", &[name, &material.name]))
                .clicked()
            {
                taken = Some(material.clone());
            }
        }
        ui.separator();
        ui.weak(tr("material.table"));
        list_choice::show_scroll_bar(ui);
        egui::ScrollArea::vertical()
            .max_height(LIST_HEIGHT)
            .show(ui, |ui| {
                for index in 0..materials::count() {
                    let found = (materials::designation(index), materials::material(index));
                    let (Some([symbol, number]), Some(material)) = found else {
                        continue;
                    };
                    // Not every material has a number.
                    let entry = match number.is_empty() {
                        true => symbol.to_string(),
                        false => fill("material.entry", &[symbol, number]),
                    };
                    if ui.button(entry).clicked() {
                        taken = Some(material);
                    }
                }
            });
        if taken.is_some() {
            ui.close();
        }
    })
    .response
    .on_hover_text(tr("material.take_hint"));
    taken
}

fn row(ui: &mut Ui, index: usize, body: &mut Body, others: &[(String, Material)]) {
    canvas::body_label(ui, index, &body.name);
    let material = &mut body.material;
    cells::name(ui, &mut material.name);
    cells::number(ui, &mut material.modulus);
    cells::number(ui, &mut material.limit_pressure);
    cells::number(ui, &mut material.tensile_strength);
    cells::number(ui, &mut material.shear_strength);
    cells::number(ui, &mut material.proof_stress);
    cells::number(ui, &mut material.expansion);
    cells::number(ui, &mut material.poisson);
    cells::number(ui, &mut body.temperature);
    if let Some(taken) = take_menu(ui, others) {
        *material = taken;
    }
    ui.end_row();
}

/// Column heads of the material table with `unit` joining a quantity and
/// its unit; `temperature` is the name of the temperature.
fn head_with(unit: fn(&str, &str) -> String, temperature: &str) -> Vec<String> {
    vec![
        tr("input.body").to_string(),
        tr("material.name").to_string(),
        unit(tr("material.modulus"), UNIT_STRESS),
        unit(tr("material.limit_pressure"), UNIT_STRESS),
        unit(tr("material.tensile_strength"), UNIT_STRESS),
        unit(tr("material.shear_strength"), UNIT_STRESS),
        unit(tr("material.proof_stress"), UNIT_STRESS),
        unit(tr("material.expansion"), tr("unit.expansion")),
        tr("material.poisson").to_string(),
        unit(temperature, tr("unit.celsius")),
    ]
}

/// Column heads of the material table in one line each, for the report.
pub fn head() -> Vec<String> {
    head_with(cells::with_unit, tr("material.temperature"))
}

/// Column heads with the units on a line of their own and the name of the
/// temperature broken at its first space, so that the table with its last
/// column of buttons fits beside the view; Poisson's ratio explains itself
/// in a tooltip.
fn hinted_head(ui: &mut Ui) {
    let poisson = tr("material.poisson");
    let temperature = tr("material.temperature").replacen(' ', "\n", 1);
    for text in head_with(cells::stacked_unit, &temperature) {
        let response = cells::formula_strong(ui, &text);
        if text == poisson {
            response.on_hover_text(tr("material.poisson_hint"));
        }
    }
    ui.end_row();
}

pub fn show(ui: &mut Ui, bodies: &mut [Body]) {
    let all: Vec<(String, Material)> = bodies
        .iter()
        .map(|body| (body.name.clone(), body.material.clone()))
        .collect();
    egui::Grid::new("materials").striped(true).show(ui, |ui| {
        hinted_head(ui);
        for (index, body) in bodies.iter_mut().enumerate() {
            // The other bodies offer their values.
            let mut others = all.clone();
            others.remove(index);
            row(ui, index, body, &others);
        }
    });
    hot_moduli(ui, bodies);
}

/// E_PT of every body away from room temperature or with an own value:
/// the value that follows, or the own one.
fn hot_moduli(ui: &mut Ui, bodies: &mut [Body]) {
    let warm = |body: &Body| body.temperature != ROOM_TEMPERATURE || body.modulus_hot.is_some();
    if !bodies.iter().any(warm) {
        return;
    }
    ui.label(tr("material.hot_title"));
    egui::Grid::new("hot_moduli").striped(true).show(ui, |ui| {
        for (index, body) in bodies.iter_mut().enumerate() {
            if !warm(body) {
                continue;
            }
            canvas::body_label(ui, index, &body.name);
            ui.end_row();
            let derived = body.derived_hot_modulus();
            let keys = ["material.modulus_hot", "material.modulus_hot_hint"];
            guideline(ui, keys, &mut body.modulus_hot, Some(derived), UNIT_STRESS);
        }
    });
}
