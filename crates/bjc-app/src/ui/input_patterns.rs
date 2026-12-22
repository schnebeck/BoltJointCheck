// BoltJointCheck - crates/bjc-app/src/ui/input_patterns.rs
// Input table of the bolt patterns.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::bolt_share::prune;
use bjc_core::model::{Joint, Layout, LayoutKind, Pattern};
use bjc_core::validate::Issue;
use eframe::egui::{self, Ui};

use super::pattern_columns::{cell, layout_values, BOLT_COLUMN};
use super::{bolt_choice, cells, input_fasteners, list_choice, pattern_wizard, sizing_window};
use crate::i18n::tr;
use crate::texts::layout_name;

/// Count and spacing that a pattern starts with.
const DEFAULT_COUNT: usize = 4;
const DEFAULT_SPACING: f64 = 50.0;
const LAYOUT_WIDTH: f32 = 112.0;
const UNIT_LENGTH: &str = "mm";

/// A single bolt of the fastener type of the last row.
pub(super) fn new_pattern(patterns: &[Pattern]) -> Pattern {
    let name = format!("S{}", patterns.len() + 1);
    Pattern {
        fastener: patterns.last().map_or(0, |last| last.fastener),
        ..Pattern::single(&name, 0.0, 0.0)
    }
}

/// The layout of another kind. Count, length and angle are kept where both
/// kinds have them.
pub(super) fn switched(layout: Layout, kind: LayoutKind) -> Layout {
    let (count, length, angle) = match layout {
        Layout::Single => (DEFAULT_COUNT, DEFAULT_SPACING, 0.0),
        Layout::Line {
            count,
            spacing,
            angle,
        } => (count, spacing, angle),
        Layout::Grid {
            count_x, spacing_x, ..
        } => (count_x, spacing_x, 0.0),
        Layout::Circle {
            count,
            diameter,
            angle,
        } => (count, diameter, angle),
    };
    match kind {
        LayoutKind::Single => Layout::Single,
        LayoutKind::Line => Layout::Line {
            count,
            spacing: length,
            angle,
        },
        LayoutKind::Grid => Layout::Grid {
            count_x: count,
            count_z: count,
            spacing_x: length,
            spacing_z: length,
        },
        LayoutKind::Circle => Layout::Circle {
            count,
            diameter: length,
            angle,
        },
    }
}

fn layout_cell(ui: &mut Ui, index: usize, layout: &mut Layout) {
    let current = layout.kind();
    let salt = ("pattern_layout", index);
    let picked = list_choice::pick(
        ui,
        salt,
        LAYOUT_WIDTH,
        current,
        LayoutKind::ALL,
        layout_name,
    );
    if let Some(kind) = picked {
        *layout = switched(*layout, kind);
    }
}

/// The row of the pattern `index`: whether it asks for its removal, and
/// the place of the box that defines its bolt.
fn row(ui: &mut Ui, joint: &mut Joint, index: usize) -> (bool, egui::Rect) {
    let mut removed = false;
    let mut place = egui::Rect::NOTHING;
    ui.horizontal(|ui| {
        let pattern = &mut joint.patterns[index];
        cell(ui, 0, |ui| cells::name(ui, &mut pattern.name));
        cell(ui, 1, |ui| layout_cell(ui, index, &mut pattern.layout));
        cell(ui, 2, |ui| cells::number(ui, &mut pattern.x));
        cell(ui, 3, |ui| cells::number(ui, &mut pattern.z));
        layout_values(ui, &mut pattern.layout);
        place = cell(ui, BOLT_COLUMN, |ui| bolt_choice::show(ui, joint, index));
        cell(ui, 10, |ui| {
            let edit = ui.small_button(tr("wizard.edit_mark"));
            if edit.on_hover_text(tr("wizard.edit")).clicked() {
                pattern_wizard::open_row(ui.ctx(), joint, index);
            }
        });
        removed = cell(ui, 11, cells::remove_button);
    });
    (removed, place)
}

/// Column heads of the pattern table for the report.
pub fn head() -> Vec<String> {
    head_with(cells::with_unit)
}

/// Column heads with `unit` joining a quantity and its unit.
fn head_with(unit: fn(&str, &str) -> String) -> Vec<String> {
    vec![
        tr("input.name").to_string(),
        tr("input.layout").to_string(),
        unit("x", UNIT_LENGTH),
        unit("z", UNIT_LENGTH),
        tr("input.count").to_string(),
        unit(tr("input.spacing"), UNIT_LENGTH),
        unit(tr("input.angle"), tr("unit.degree")),
        tr("input.count_second").to_string(),
        unit(tr("input.spacing_second"), UNIT_LENGTH),
        tr("input.fastener").to_string(),
        tr("seat.column").to_string(),
    ]
}

/// The heads of the table, in the widths of its columns.
fn heads(ui: &mut Ui) {
    let mut texts = head_with(cells::stacked_unit);
    texts.truncate(BOLT_COLUMN);
    texts.push(tr("bolt.column").to_string());
    ui.horizontal(|ui| {
        for (column, text) in texts.iter().enumerate() {
            cell(ui, column, |ui| cells::formula_strong(ui, text));
        }
    });
}

/// The table of the patterns, each with the bolt it defines below it.
/// `issues` are the findings of the joint as the frame starts.
pub fn show(ui: &mut Ui, joint: &mut Joint, issues: &[Issue]) {
    heads(ui);
    let mut removed = None;
    for index in 0..joint.patterns.len() {
        let stripe = index % 2 == 1;
        let fill = if stripe {
            ui.visuals().faint_bg_color
        } else {
            egui::Color32::TRANSPARENT
        };
        egui::Frame::NONE.fill(fill).show(ui, |ui| {
            ui.push_id(("pattern", index), |ui| {
                let (remove, place) = row(ui, joint, index);
                if remove {
                    removed = Some(index);
                }
                input_fasteners::show(ui, joint, index, issues, place);
            });
        });
    }
    if removed.is_some() {
        cells::apply_removal(&mut joint.patterns, removed);
        prune(joint);
    }
    let [added, wizard] = ui
        .horizontal(|ui| {
            let added = cells::add_button(ui);
            let wizard = ui.button(tr("wizard.open"));
            let wizard = wizard.on_hover_text(tr("wizard.open_hint")).clicked();
            sizing_window::button(ui, joint);
            [added, wizard]
        })
        .inner;
    if added {
        let pattern = new_pattern(&joint.patterns);
        joint.patterns.push(pattern);
    }
    if wizard {
        pattern_wizard::open_new(ui.ctx(), joint);
    }
}
