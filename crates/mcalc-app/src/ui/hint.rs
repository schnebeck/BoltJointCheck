// MCalc - crates/mcalc-app/src/ui/hint.rs
// Longer explanations behind a small (i) mark that shows and hides them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! An explanation starts shown, the mark before it. A click on the mark
//! hides the text, a second click shows it again; while hidden, the text
//! appears as long as the pointer rests on the mark. The state belongs to
//! the explanation, not to the place: an explanation that stands under
//! every bolt is hidden under all of them at once, and the state outlasts
//! a restart of the program.

use eframe::egui::{self, Align2, FontId, Id, Response, Sense, Stroke, Ui, Vec2};

use super::cells;

/// Edge of the square that holds the mark.
const MARK_SIZE: f32 = 16.0;
/// Width of the text that appears on the hidden mark.
const TIP_WIDTH: f32 = 420.0;

/// The round (i) mark; strong while the text is shown, weak while hidden.
fn mark(ui: &mut Ui, shown: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(MARK_SIZE), Sense::click());
    let color = if response.hovered() {
        ui.visuals().strong_text_color()
    } else if shown {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    let painter = ui.painter();
    let radius = MARK_SIZE / 2.0 - 1.5;
    painter.circle_stroke(rect.center(), radius, Stroke::new(1.2, color));
    let font = FontId::proportional(MARK_SIZE * 0.7);
    painter.text(rect.center(), Align2::CENTER_CENTER, "i", font, color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The text, wrapped at the right edge of the room beside the mark, also
/// where a table beside it is wider than the view.
fn text_block(ui: &mut Ui, text: &str) {
    let visible = ui.clip_rect().right() - ui.cursor().left();
    let width = ui.available_width().min(visible).max(MARK_SIZE);
    ui.set_max_width(width);
    let job = cells::formula_job(ui, text, ui.visuals().weak_text_color());
    ui.add(egui::Label::new(job).wrap());
}

/// The explanation `text` behind its mark. `key` names the explanation and
/// keeps its state; explanations with the same key share it.
pub fn show(ui: &mut Ui, key: &str, text: &str) {
    let id = Id::unique(("hint", key));
    let shown = ui.data_mut(|data| *data.get_persisted_mut_or(id, true));
    ui.horizontal_top(|ui| {
        let response = mark(ui, shown);
        let response = if shown {
            response.on_hover_text(crate::i18n::tr("hint.hide"))
        } else {
            response.on_hover_ui(|ui| {
                ui.set_max_width(TIP_WIDTH);
                cells::formula(ui, text);
            })
        };
        if response.clicked() {
            ui.data_mut(|data| data.insert_persisted(id, !shown));
        }
        if shown {
            ui.vertical(|ui| text_block(ui, text));
        }
    });
}

/// The explanation with the text of `key`.
pub fn keyed(ui: &mut Ui, key: &'static str) {
    show(ui, key, crate::i18n::tr(key));
}
