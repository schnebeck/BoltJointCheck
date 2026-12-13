// MCalc - crates/mcalc-app/src/ui/input_fem_solid.rs
// Input rows for the settings of the solid bolt in the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::Ui;
use mcalc_core::data::fastener::head_height;
use mcalc_core::fem::MeshLevel;
use mcalc_core::fem_solid::{Bearing, SolidSettings, ThreadDiameter};
use mcalc_core::model::Joint;

use super::cells;
use super::input_assembly::{hinted_choice, hinted_row};
use crate::i18n::tr;

/// Most elements around the circumference that the field takes.
const MOST_DIVISIONS: usize = 48;
/// Fewest elements around the circumference.
const FEWEST_DIVISIONS: usize = 6;

pub fn thread_text(choice: ThreadDiameter) -> &'static str {
    match choice {
        ThreadDiameter::Core => tr("fem.solid_thread_core"),
        ThreadDiameter::Stress => tr("fem.solid_thread_stress"),
        ThreadDiameter::Nominal => tr("fem.solid_thread_nominal"),
    }
}

pub fn bearing_text(choice: Bearing) -> &'static str {
    match choice {
        Bearing::Bonded => tr("fem.solid_bearing_bonded"),
        Bearing::Contact => tr("fem.solid_bearing_contact"),
    }
}

/// Head height of the product standard for the first fastener type in use.
pub fn standard_head(joint: &Joint) -> Option<f64> {
    let first = joint.used_fasteners().first().copied().unwrap_or(0);
    let fastener = joint.fasteners.get(first)?;
    head_height(fastener.head_kind, fastener.diameter)
}

fn head_row(ui: &mut Ui, standard: Option<f64>, height: &mut Option<f64>) {
    hinted_row(ui, "fem.solid_head", "fem.solid_head_hint", "mm", |ui| {
        ui.horizontal(|ui| {
            let mut given = height.is_some();
            ui.checkbox(&mut given, tr("fem.solid_given"));
            match (given, height.as_mut()) {
                (true, Some(value)) => cells::number(ui, value),
                (true, None) => *height = Some(standard.unwrap_or(10.0)),
                (false, _) => {
                    *height = None;
                    let shown = standard.map_or(String::new(), |value| format!("{value}"));
                    ui.label(shown);
                }
            }
        });
    });
}

fn divisions_row(ui: &mut Ui, level: MeshLevel, divisions: &mut Option<u32>) {
    let standard = match level {
        MeshLevel::Coarse => 8,
        MeshLevel::Fine => 16,
    };
    hinted_row(
        ui,
        "fem.solid_divisions",
        "fem.solid_divisions_hint",
        "",
        |ui| {
            ui.horizontal(|ui| {
                let mut given = divisions.is_some();
                ui.checkbox(&mut given, tr("fem.solid_given"));
                match (given, divisions.as_mut()) {
                    (true, Some(value)) => {
                        let mut count = *value as usize;
                        cells::count(ui, &mut count, MOST_DIVISIONS);
                        *value = count.max(FEWEST_DIVISIONS) as u32;
                    }
                    (true, None) => *divisions = Some(standard),
                    (false, _) => {
                        *divisions = None;
                        ui.label(format!("{standard}"));
                    }
                }
            });
        },
    );
}

/// The rows of the solid bolt, inside the grid of the FE settings.
pub fn rows(ui: &mut Ui, head: Option<f64>, level: MeshLevel, settings: &mut SolidSettings) {
    let keys = ["fem.solid_thread", "fem.solid_thread_hint"];
    hinted_choice(
        ui,
        keys,
        &mut settings.thread,
        &ThreadDiameter::ALL,
        thread_text,
    );
    let keys = ["fem.solid_bearing", "fem.solid_bearing_hint"];
    hinted_choice(ui, keys, &mut settings.bearing, &Bearing::ALL, bearing_text);
    head_row(ui, head, &mut settings.head_height);
    divisions_row(ui, level, &mut settings.divisions);
}
