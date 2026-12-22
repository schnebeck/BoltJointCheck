// BoltJointCheck - crates/bjc-app/src/ui/result_verdict.rs
// The overall verdict of the verification above the results.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A green frame when the verification is passed, a red one that names the
//! failing rows when it is not, and a weak line while the verification with
//! the loads of the finite element method is still to come. The verdict
//! cells of the tables take the same colours.

use bjc_core::table::Cell;
use eframe::egui::{self, Color32, Ui, Visuals};

use super::cells;
use crate::i18n::tr;
use crate::session::{Checked, Session};
use crate::verdict::{self, Outcome, FAILED, FULFILLED};

const STROKE_WIDTH: f32 = 1.5;
const MARGIN: f32 = 8.0;

/// Colour of a verdict cell; none for other cells.
pub fn color(visuals: &Visuals, cell: &Cell) -> Option<Color32> {
    match cell {
        Cell::Label(key) if *key == FULFILLED => Some(green(visuals)),
        Cell::Label(key) if *key == FAILED => Some(visuals.error_fg_color),
        cell if verdict::is_warning(cell) => Some(visuals.warn_fg_color),
        _ => None,
    }
}

/// The color of a written verdict; none for any other text.
pub(super) fn color_of(visuals: &Visuals, text: &str) -> Option<Color32> {
    let warnings = [verdict::WARNED, verdict::PARTLY_OPEN, verdict::UNPROVEN];
    let keys = [FULFILLED, FAILED].into_iter().chain(warnings);
    let key = keys.into_iter().find(|key| tr(key) == text)?;
    color(visuals, &Cell::Label(key))
}

pub(super) fn green(visuals: &Visuals) -> Color32 {
    if visuals.dark_mode {
        Color32::from_rgb(110, 200, 120)
    } else {
        Color32::from_rgb(30, 125, 55)
    }
}

/// The verdict above the results; nothing while no row has one.
pub fn show(ui: &mut Ui, session: &Session, checked: &Checked) {
    let Some(found) = verdict::of(session, checked) else {
        return;
    };
    let color = match found.outcome {
        Outcome::Passed => green(ui.visuals()),
        Outcome::Warned => ui.visuals().warn_fg_color,
        Outcome::Failed => ui.visuals().error_fg_color,
        Outcome::Pending => {
            ui.weak(found.headline);
            return;
        }
    };
    egui::Frame::group(ui.style())
        .stroke((STROKE_WIDTH, color))
        .inner_margin(MARGIN)
        .show(ui, |ui| {
            // The frame ends at the visible edge and its lines wrap there,
            // although the tables below may be wider.
            let visible = ui.clip_rect().right() - ui.cursor().left();
            ui.set_width(ui.available_width().min(visible));
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
            ui.colored_label(color, egui::RichText::new(&found.headline).strong());
            for line in found.lines.iter().chain(&found.details) {
                cells::formula_text(ui, line, color);
            }
        });
}
