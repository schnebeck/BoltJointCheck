// BoltJointCheck - crates/bjc-app/src/ui/norm_marks.rs
// Number fields that the standards fill, marked by their state.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A field that the standards fill is green while it holds the value of the
//! standards for the current size and head. Once the standards were taken
//! over, a field that differs from them is yellow. The hover text names the
//! value of the standards. A field without a value of the standards, or of
//! a type that never took them over and differs, stays plain.

use eframe::egui::{Color32, Ui, Visuals};

use super::cells;
use super::number_field::{self, Digits};
use crate::i18n::{fill, tr};
use crate::texts::plain_number;

/// Largest difference at which a value counts as the value of the standards.
const SAME: f64 = 1e-6;
const LIGHT_STANDARD: Color32 = Color32::from_rgb(208, 238, 214);
const LIGHT_CHANGED: Color32 = Color32::from_rgb(255, 241, 186);
const DARK_STANDARD: Color32 = Color32::from_rgb(30, 70, 44);
const DARK_CHANGED: Color32 = Color32::from_rgb(84, 70, 22);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Plain,
    /// The value of the standards.
    Standard,
    /// Differs from the value of the standards that was taken over.
    Changed(f64),
}

/// The mark of `value`; `standard` is the value of the standards, `taken`
/// tells whether the type took the standards over.
pub fn mark(value: f64, standard: Option<f64>, taken: bool) -> Mark {
    match standard {
        Some(standard) if (value - standard).abs() <= SAME => Mark::Standard,
        Some(standard) if taken => Mark::Changed(standard),
        _ => Mark::Plain,
    }
}

/// Background of a marked field in the light or the dark theme.
pub fn tint(visuals: &Visuals, mark: Mark) -> Option<Color32> {
    let dark = visuals.dark_mode;
    match mark {
        Mark::Plain => None,
        Mark::Standard if dark => Some(DARK_STANDARD),
        Mark::Standard => Some(LIGHT_STANDARD),
        Mark::Changed(_) if dark => Some(DARK_CHANGED),
        Mark::Changed(_) => Some(LIGHT_CHANGED),
    }
}

/// A number field with the background and the hover text of its mark.
pub fn number(ui: &mut Ui, value: &mut f64, standard: Option<f64>, taken: bool) {
    let mark = mark(*value, standard, taken);
    let response = ui
        .scope(|ui| {
            if let Some(color) = tint(ui.visuals(), mark) {
                ui.visuals_mut().text_edit_bg_color = Some(color);
            }
            number_field::show(ui, value, Digits::Decimal)
        })
        .inner;
    match mark {
        Mark::Plain => {}
        Mark::Standard => {
            response.on_hover_text(tr("bolt.standard_value"));
        }
        Mark::Changed(standard) => {
            let text = fill("bolt.changed_value", &[&plain_number(standard)]);
            response.on_hover_text(text);
        }
    }
}

/// A row of a form grid: name, marked number field and unit.
pub fn row(
    ui: &mut Ui,
    key: &'static str,
    unit: &str,
    value: &mut f64,
    standard: (Option<f64>, bool),
) {
    cells::formula(ui, tr(key));
    number(ui, value, standard.0, standard.1);
    cells::formula(ui, unit);
    ui.end_row();
}
