// MCalc - crates/mcalc-app/src/ui/input_patterns.rs
// Input table of the bolt patterns.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Ui};
use mcalc_core::fastener::Fastener;
use mcalc_core::model::{Joint, Layout, LayoutKind, Pattern};
use mcalc_core::pattern::COUNT_LIMIT;
use mcalc_core::seat::{seat_pattern, Seat};

use super::{cells, list_choice, pattern_wizard, seat_choice, type_choice};
use crate::i18n::tr;
use crate::texts::layout_name;

/// Count and spacing that a pattern starts with.
const DEFAULT_COUNT: usize = 4;
const DEFAULT_SPACING: f64 = 50.0;
const LAYOUT_WIDTH: f32 = 112.0;
/// Width of the type choice; a longer name is cut and shown in full on hover.
const TYPE_WIDTH: f32 = 110.0;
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

fn blank(ui: &mut Ui, cells: usize) {
    for _ in 0..cells {
        ui.label("");
    }
}

/// The five cells of the layout: count, spacing or diameter, angle, second
/// count and second spacing. A layout leaves the cells it has no use for
/// empty.
fn layout_values(ui: &mut Ui, layout: &mut Layout) {
    match layout {
        Layout::Single => blank(ui, 5),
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
            cells::count(ui, count, COUNT_LIMIT);
            cells::number(ui, length);
            cells::number(ui, angle);
            blank(ui, 2);
        }
        Layout::Grid {
            count_x,
            count_z,
            spacing_x,
            spacing_z,
        } => {
            cells::count(ui, count_x, COUNT_LIMIT);
            cells::number(ui, spacing_x);
            blank(ui, 1);
            cells::count(ui, count_z, COUNT_LIMIT);
            cells::number(ui, spacing_z);
        }
    }
}

/// What the row asks for: its removal or another seat of the head.
struct Wish {
    removed: bool,
    seat: Option<Seat>,
}

fn row(ui: &mut Ui, index: usize, pattern: &mut Pattern, fasteners: &[Fastener]) -> Wish {
    cells::name(ui, &mut pattern.name);
    layout_cell(ui, index, &mut pattern.layout);
    cells::number(ui, &mut pattern.x);
    cells::number(ui, &mut pattern.z);
    layout_values(ui, &mut pattern.layout);
    let chosen = ui.scope(|ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
        let fastener = &mut pattern.fastener;
        type_choice::show(ui, index, TYPE_WIDTH, fastener, fasteners, true);
    });
    chosen
        .response
        .on_hover_text(type_choice::entry(fasteners, pattern.fastener));
    let seat = seat_choice::show(ui, index, fasteners.get(pattern.fastener));
    let edit = ui.small_button(tr("wizard.edit_mark"));
    if edit.on_hover_text(tr("wizard.edit")).clicked() {
        pattern_wizard::open_row(ui.ctx(), index, pattern);
    }
    let removed = cells::remove_button(ui);
    ui.end_row();
    Wish { removed, seat }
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

pub fn show(ui: &mut Ui, joint: &mut Joint) {
    cells::formula_weak(ui, tr("input.bolt_hint"));
    let mut removed = None;
    let mut seated = None;
    egui::Grid::new("patterns").striped(true).show(ui, |ui| {
        cells::head(ui, &head_with(cells::stacked_unit));
        for (index, pattern) in joint.patterns.iter_mut().enumerate() {
            let wish = row(ui, index, pattern, &joint.fasteners);
            if wish.removed {
                removed = Some(index);
            }
            if let Some(seat) = wish.seat {
                seated = Some((index, seat));
            }
        }
    });
    if let Some((index, seat)) = seated {
        seat_pattern(joint, index, seat);
    }
    let patterns = &mut joint.patterns;
    cells::apply_removal(patterns, removed);
    ui.horizontal(|ui| {
        if cells::add_button(ui) {
            patterns.push(new_pattern(patterns));
        }
        let wizard = ui.button(tr("wizard.open"));
        if wizard.on_hover_text(tr("wizard.open_hint")).clicked() {
            pattern_wizard::open_new(ui.ctx(), patterns);
        }
    });
}
