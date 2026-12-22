// BoltJointCheck - crates/bjc-app/src/ui/hint.rs
// Longer explanations behind a small (i) mark that shows and hides them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! An explanation starts with its first sentence alone and a link to the
//! rest. The link and the mark at the end of the line before it, a title, a
//! header or a switch, open the whole text and close it again; while it is
//! closed, the whole text also appears as long as the pointer rests on the
//! mark. The state belongs to the explanation, not to the place: one that
//! stands under every bolt opens under all of them at once, and the state
//! outlasts a restart of the program.

use eframe::egui::{
    self, Align, Align2, FontId, Id, Rect, Response, Sense, Stroke, TextFormat, TextStyle, Ui, Vec2,
};

use super::cells;
use crate::i18n::tr;

/// Edge of the square that holds the mark.
const MARK_SIZE: f32 = 16.0;
/// Width of the text that appears on the hidden mark.
const TIP_WIDTH: f32 = 420.0;
/// Room between a title and its mark.
const TITLE_GAP: f32 = 8.0;
/// Room between an explanation and the words that open it.
const LINK_GAP: f32 = 8.0;

fn state_id(key: &str) -> Id {
    Id::unique(("hint_open", key))
}

/// Whether the explanation `key` is shown.
fn shown(ui: &Ui, key: &str) -> bool {
    ui.data_mut(|data| *data.get_persisted_mut_or(state_id(key), false))
}

/// The round (i) mark in `rect`; strong while the text is shown, weak while
/// hidden. A click switches the explanation `key`.
fn mark_at(ui: &mut Ui, rect: Rect, key: &str, text: &str) {
    let id = state_id(key);
    let shown = shown(ui, key);
    let response = ui.interact(rect, id.with("mark"), Sense::click());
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
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let response = if shown {
        response.on_hover_text(tr("hint.hide"))
    } else {
        response.on_hover_ui(|ui| {
            ui.set_max_width(TIP_WIDTH);
            cells::formula(ui, text);
        })
    };
    if response.clicked() {
        ui.data_mut(|data| data.insert_persisted(id, !shown));
    }
}

/// The mark of the explanation `key` at the end of the line of `anchor`.
/// It takes no room of the layout.
pub fn mark_after(ui: &mut Ui, anchor: &Response, key: &'static str) {
    let center = egui::pos2(
        anchor.rect.right() + TITLE_GAP + MARK_SIZE / 2.0,
        anchor.rect.center().y,
    );
    let rect = Rect::from_center_size(center, Vec2::splat(MARK_SIZE));
    mark_at(ui, rect, key, tr(key));
}

/// The first sentence of an explanation.
pub fn first_sentence(text: &str) -> &str {
    let end = text.find(". ").map_or(text.len(), |at| at + 1);
    &text[..end]
}

/// The explanation of `key`: its first sentence, or all of it while open.
pub fn text(ui: &mut Ui, key: &'static str) {
    words(ui, key, tr(key));
}

/// Like `text`, for an explanation whose places are filled in. The words
/// that open and close it end the last line; a click anywhere on the text
/// does the same.
pub fn words(ui: &mut Ui, key: &'static str, whole: &str) {
    let first = first_sentence(whole);
    let open = shown(ui, key);
    let said = if open { whole } else { first };
    let mut job = cells::formula_job(ui, said, ui.visuals().weak_text_color());
    let more = first.len() < whole.len();
    if more {
        let caption = if open { "hint.less" } else { "hint.more" };
        let format = TextFormat {
            font_id: TextStyle::Body.resolve(ui.style()),
            color: ui.visuals().hyperlink_color,
            valign: Align::BOTTOM,
            ..Default::default()
        };
        job.append(tr(caption), LINK_GAP, format);
    }
    let visible = ui.clip_rect().right() - ui.cursor().left();
    let width = ui.available_width().min(visible).max(MARK_SIZE);
    let label = egui::Label::new(job).wrap();
    let label = if more {
        label.selectable(false).sense(Sense::click())
    } else {
        label
    };
    let response = ui
        .scope(|ui| {
            ui.set_max_width(width);
            ui.add(label)
        })
        .inner;
    if !more {
        return;
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        ui.data_mut(|data| data.insert_persisted(state_id(key), !open));
    }
}
