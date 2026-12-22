// BoltJointCheck - crates/bjc-app/src/ui/sizing_notes.rs
// Suggestion and notes above the table of the bolt variants.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The suggestion names the smallest bolt of every class that passes. The
//! notes tell where the comparison is less than a verification: for bolts
//! without standard sizes and outside the model calculation.

use bjc_core::model::Joint;
use bjc_core::sizing::resizable;
use eframe::egui::Ui;

use super::cells;
use super::sizing_window::Sheet;
use crate::i18n::{fill, tr};
use crate::sizing::{self, State};
use crate::standing;
use crate::texts::size_name;

/// The smallest size of every class that passes, in one line.
pub(super) fn suggestion(sheet: &Sheet) -> String {
    let mut found = Vec::new();
    let mut unproven = false;
    for (column, class) in sheet.classes.iter().enumerate() {
        if let Some((row, _)) = sizing::smallest(&sheet.grid, column) {
            let variant = &sheet.grid[row][column];
            unproven |= variant.state == State::Unproven;
            let size = size_name(variant.diameter);
            found.push(fill("sizing.smallest", &[class.designation(), &size]));
        }
    }
    if found.is_empty() {
        let mut all = sheet.grid.iter().flatten();
        let blocked = all.all(|variant| variant.state == State::Impossible);
        // An error of the input stops every variant for the same reason.
        return match &sheet.present {
            Some(present) if blocked => fill("sizing.blocked", &[&present.reason]),
            _ => tr("sizing.none").to_string(),
        };
    }
    let key = match unproven {
        true => "sizing.suggested_unproven",
        false => "sizing.suggested",
    };
    fill(key, &[&found.join(", ")])
}

/// What the user has to know about the comparison of this joint.
pub(super) fn limits(ui: &mut Ui, joint: &Joint, sheet: &Sheet, fem: bool) {
    let warn = ui.visuals().warn_fg_color;
    if !resizable(joint) {
        cells::formula_text(ui, tr("sizing.special"), warn);
    }
    for limit in &sheet.limits {
        cells::formula_text(ui, &standing::limit_text(limit), warn);
    }
    if !sheet.limits.is_empty() || fem {
        cells::formula_text(ui, tr("sizing.model_only"), warn);
    }
}
