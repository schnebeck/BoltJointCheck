// BoltJointCheck - crates/bjc-app/src/ui/pattern_columns.rs
// Columns of the pattern table: widths, cells and the layout values.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every row of the pattern table is laid out on its own, so that the bolt
//! of a row can stand below it. The cells have fixed widths and therefore
//! line up under the heads.

use bjc_core::model::Layout;
use bjc_core::pattern::COUNT_LIMIT;
use eframe::egui::{self, Ui};

use super::cells;

/// Widths of the columns of the table: name, layout, x, z, count, spacing
/// or diameter, angle, second count, second spacing, bolt, edit, remove.
const WIDTHS: [f32; 12] = [
    70.0, 118.0, 48.0, 48.0, 44.0, 52.0, 52.0, 44.0, 48.0, 96.0, 22.0, 22.0,
];
pub const BOLT_COLUMN: usize = 9;
/// Index of the first of the five columns of the layout values.
const VALUES: usize = 4;

/// One cell of the width of the column `column`, so that the rows, each
/// laid out on its own, line up under the heads.
pub fn cell<R>(ui: &mut Ui, column: usize, add: impl FnOnce(&mut Ui) -> R) -> R {
    let width = WIDTHS[column];
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let shown = ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_width(width);
        ui.set_max_width(width);
        add(ui)
    });
    shown.inner
}

/// The five cells of the layout: count, spacing or diameter, angle, second
/// count and second spacing. A layout leaves the cells it has no use for
/// empty.
pub fn layout_values(ui: &mut Ui, layout: &mut Layout) {
    let column = |offset: usize| VALUES + offset;
    match layout {
        Layout::Single => {
            for offset in 0..5 {
                cell(ui, column(offset), |_| {});
            }
        }
        Layout::Line {
            count,
            spacing: length,
            angle,
        }
        | Layout::Circle {
            count,
            diameter: length,
            angle,
        } => {
            cell(ui, column(0), |ui| cells::count(ui, count, COUNT_LIMIT));
            cell(ui, column(1), |ui| cells::number(ui, length));
            cell(ui, column(2), |ui| cells::number(ui, angle));
            cell(ui, column(3), |_| {});
            cell(ui, column(4), |_| {});
        }
        Layout::Grid {
            count_x,
            count_z,
            spacing_x,
            spacing_z,
        } => {
            cell(ui, column(0), |ui| cells::count(ui, count_x, COUNT_LIMIT));
            cell(ui, column(1), |ui| cells::number(ui, spacing_x));
            cell(ui, column(2), |_| {});
            cell(ui, column(3), |ui| cells::count(ui, count_z, COUNT_LIMIT));
            cell(ui, column(4), |ui| cells::number(ui, spacing_z));
        }
    }
}
