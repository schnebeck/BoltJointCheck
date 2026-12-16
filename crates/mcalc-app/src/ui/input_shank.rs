// MCalc - crates/mcalc-app/src/ui/input_shank.rs
// Sections of the shank of one bolt type, such as waist and centring collar.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! One line per section from the head downwards, each with length and
//! diameter. A new section takes the rest of the plain shank and the
//! diameter of a waist, 0.9 d_3, the value of example B4 of VDI 2230
//! Blatt 1.

use eframe::egui::{self, Ui};
use mcalc_core::data::thread;
use mcalc_core::fastener::Fastener;
use mcalc_core::shank::{ShankSection, MAX_SECTIONS};

use super::cells;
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
