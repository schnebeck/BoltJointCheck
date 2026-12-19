// BoltJointCheck - crates/bjc-app/src/ui/input_loads.rs
// Input table of the external loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::Load;
use eframe::egui::{self, Ui};

use super::cells;
use crate::i18n::tr;

/// Moments are stored in N mm and edited in N m.
const NMM_PER_NM: f64 = 1000.0;

fn new_load(loads: &[Load]) -> Load {
    Load {
        name: format!("L{}", loads.len() + 1),
        point: [0.0; 3],
        force: [0.0; 3],
        moment: [0.0; 3],
        plate_pressure: false,
    }
}

fn row(ui: &mut Ui, load: &mut Load) -> bool {
    cells::name(ui, &mut load.name);
    for coordinate in &mut load.point {
        cells::number(ui, coordinate);
    }
    for component in &mut load.force {
        cells::number(ui, component);
    }
    for component in &mut load.moment {
        cells::scaled_number(ui, component, NMM_PER_NM);
    }
    ui.checkbox(&mut load.plate_pressure, "")
        .on_hover_text(tr("input.plate_pressure_hint"));
    let removed = cells::remove_button(ui);
    ui.end_row();
    removed
}

pub fn show(ui: &mut Ui, loads: &mut Vec<Load>) {
    let mut removed = None;
    egui::Grid::new("loads").striped(true).show(ui, |ui| {
        cells::head(
            ui,
            &[
                tr("input.name").to_string(),
                cells::with_unit("x", "mm"),
                cells::with_unit("y", "mm"),
                cells::with_unit("z", "mm"),
                cells::with_unit("F_x", "N"),
                cells::with_unit("F_y", "N"),
                cells::with_unit("F_z", "N"),
                cells::with_unit("M_x", "Nm"),
                cells::with_unit("M_y", "Nm"),
                cells::with_unit("M_z", "Nm"),
                tr("input.plate_pressure").to_string(),
            ],
        );
        for (index, load) in loads.iter_mut().enumerate() {
            if row(ui, load) {
                removed = Some(index);
            }
        }
    });
    cells::apply_removal(loads, removed);
    if cells::add_button(ui) {
        loads.push(new_load(loads));
    }
}
