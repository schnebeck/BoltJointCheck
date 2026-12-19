// BoltJointCheck - crates/bjc-app/src/ui/input_shank.rs
// Sections of the shank of one bolt type, such as waist and centring collar.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! One line per section from the head downwards, each with length and
//! diameter. Below them the bore of a hollow bolt and the friction radius
//! r_a of the interface for a torque about the bolt axis. A new section takes the rest of the plain shank and the
//! diameter of a waist, 0.9 d_3, the value of example B4 of VDI 2230
//! Blatt 1.

use bjc_core::data::thread;
use bjc_core::fastener::Fastener;
use bjc_core::shank::{ShankSection, MAX_SECTIONS};
use eframe::egui::{self, Ui};

use super::input_eccentric::guideline;
use super::{cells, input_assembly};
use crate::i18n::{fill, tr};

/// Diameter of a new waist over the minor diameter d_3.
const WAIST_SHARE: f64 = 0.9;
const UNIT_LENGTH: &str = "mm";

fn new_section(fastener: &Fastener) -> ShankSection {
    let minor = thread::lookup(fastener.diameter, fastener.pitch).map(|found| found.d3);
    ShankSection {
        length: fastener.plain_shank_length().max(0.0),
        diameter: WAIST_SHARE * minor.unwrap_or(fastener.diameter),
    }
}

pub fn show(ui: &mut Ui, fastener: &mut Fastener) {
    cells::formula(ui, tr("shank.title")).on_hover_text(tr("shank.hint"));
    let mut removed = None;
    if !fastener.shank_sections.is_empty() {
        egui::Grid::new("shank_sections")
            .striped(true)
            .show(ui, |ui| {
                let [length, diameter] = [tr("shank.length"), tr("shank.diameter")];
                let heads = ["", length, "", diameter, "", ""];
                let texts: Vec<String> = heads.iter().map(|text| text.to_string()).collect();
                cells::head(ui, &texts);
                for (index, section) in fastener.shank_sections.iter_mut().enumerate() {
                    let number = (index + 1).to_string();
                    cells::formula(ui, &fill("shank.row", &[&number]));
                    cells::number(ui, &mut section.length);
                    cells::formula(ui, UNIT_LENGTH);
                    cells::number(ui, &mut section.diameter);
                    cells::formula(ui, UNIT_LENGTH);
                    if cells::remove_button(ui) {
                        removed = Some(index);
                    }
                    ui.end_row();
                }
            });
    }
    cells::apply_removal(&mut fastener.shank_sections, removed);
    if fastener.shank_sections.len() < MAX_SECTIONS && cells::add_button(ui) {
        let section = new_section(fastener);
        fastener.shank_sections.push(section);
    }
}

/// Bore of a hollow bolt and friction radius r_a; a new bore starts at
/// half the core diameter.
pub fn bore_and_radius(ui: &mut Ui, fastener: &mut Fastener) {
    egui::Grid::new("bore_radius").striped(true).show(ui, |ui| {
        let keys = ["shank.bore", "shank.bore_hint"];
        input_assembly::hinted_row(ui, keys[0], keys[1], UNIT_LENGTH, |ui| {
            let mut hollow = fastener.bore.is_some();
            if let Some(bore) = fastener.bore.as_mut() {
                cells::number(ui, bore);
            }
            if ui.checkbox(&mut hollow, tr("shank.hollow")).changed() {
                let minor = thread::lookup(fastener.diameter, fastener.pitch).map(|found| found.d3);
                let start = 0.5 * minor.unwrap_or(fastener.diameter);
                fastener.bore = hollow.then_some(start);
            }
        });
        let keys = ["shank.chamfer", "shank.chamfer_hint"];
        let hole = Some(fastener.hole_diameter);
        guideline(ui, keys, &mut fastener.chamfer, hole, UNIT_LENGTH);
        let derived = fastener.derived_friction_radius(fastener.outer_diameter);
        let keys = ["shank.friction_radius", "shank.friction_radius_hint"];
        let value = &mut fastener.friction_radius;
        guideline(ui, keys, value, Some(derived), UNIT_LENGTH);
    });
}
