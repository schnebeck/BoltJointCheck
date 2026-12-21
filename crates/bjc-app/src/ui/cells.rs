// BoltJointCheck - crates/bjc-app/src/ui/cells.rs
// Cells of the input tables: heads, number and name fields, row buttons.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::text::LayoutJob;
use eframe::egui::{self, Align, Color32, FontId, Response, TextFormat, TextStyle, Ui};

use super::number_field::{self, Digits};
use crate::i18n::tr;
use crate::markup::{self, Level};
pub use crate::texts::{stacked_unit, with_unit};

/// Smallest width of a name field; a longer name widens its field.
const NAME_WIDTH: f32 = 64.0;
/// Smallest width that a running text wraps to.
const TEXT_WIDTH: f32 = 240.0;
/// Width of an explanation that appears while the pointer rests on a text.
const TIP_WIDTH: f32 = 360.0;
const STEP_BUTTON: egui::Vec2 = egui::vec2(18.0, 16.0);
/// Half width and half height of the triangle on a step button.
const STEP_MARK: egui::Vec2 = egui::vec2(4.5, 3.5);

/// The text laid out with its subscripts and superscripts.
pub(super) fn formula_job(ui: &Ui, text: &str, color: Color32) -> LayoutJob {
    let font = TextStyle::Body.resolve(ui.style());
    let mut job = LayoutJob::default();
    for run in markup::runs(text) {
        let valign = match run.level {
            Level::Super => Align::TOP,
            Level::Base | Level::Sub => Align::BOTTOM,
        };
        let format = TextFormat {
            font_id: FontId::new(font.size * run.level.scale(), font.family.clone()),
            color,
            valign,
            ..Default::default()
        };
        job.append(&run.text, 0.0, format);
    }
    job
}

/// Label whose formula symbols carry subscripts and superscripts.
pub fn formula(ui: &mut Ui, text: &str) -> Response {
    let job = formula_job(ui, text, ui.visuals().text_color());
    ui.label(job)
}

/// A formula that stays on one line; in a wrapped row it moves on as a whole.
pub fn formula_line(ui: &mut Ui, text: &str) -> Response {
    let job = formula_job(ui, text, ui.visuals().text_color());
    ui.add(egui::Label::new(job).extend())
}

/// Running text that wraps at the visible edge, also where a table beside
/// it is wider than the view.
pub fn formula_text(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let job = formula_job(ui, text, color);
    let visible = ui.clip_rect().right() - ui.cursor().left();
    let width = ui.available_width().min(visible).max(TEXT_WIDTH);
    ui.scope(|ui| {
        ui.set_max_width(width);
        ui.label(job)
    })
    .inner
}

pub fn formula_weak(ui: &mut Ui, text: &str) -> Response {
    let color = ui.visuals().weak_text_color();
    formula_text(ui, text, color)
}

/// Caption of a button with subscripts and superscripts.
pub fn formula_caption(ui: &Ui, text: &str) -> LayoutJob {
    formula_job(ui, text, ui.visuals().widgets.inactive.text_color())
}

pub fn formula_strong(ui: &mut Ui, text: &str) -> Response {
    let job = formula_job(ui, text, ui.visuals().strong_text_color());
    ui.label(job)
}

/// Shows `explanation`, if there is one, while the pointer rests on the
/// shown text; the explanation is set like a formula and wraps.
pub fn explained(shown: Response, explanation: Option<&str>) {
    let Some(text) = explanation else {
        return;
    };
    shown.on_hover_ui(|ui| {
        ui.set_max_width(TIP_WIDTH);
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        let color = ui.visuals().text_color();
        ui.label(formula_job(ui, text, color));
    });
}

pub fn head(ui: &mut Ui, texts: &[String]) {
    for text in texts {
        formula_strong(ui, text);
    }
    ui.end_row();
}

pub fn number(ui: &mut Ui, value: &mut f64) {
    number_field::show(ui, value, Digits::Decimal);
}

/// Number field that shows the stored value divided by `factor`.
pub fn scaled_number(ui: &mut Ui, value: &mut f64, factor: f64) {
    let mut shown = *value / factor;
    if number_field::show(ui, &mut shown, Digits::Decimal).changed() {
        *value = shown * factor;
    }
}

/// Field for a count between one and `largest`.
pub fn count(ui: &mut Ui, value: &mut usize, largest: usize) {
    number_field::count(ui, value, largest);
}

pub fn name(ui: &mut Ui, value: &mut String) {
    let field = egui::TextEdit::singleline(value);
    ui.add(field.desired_width(NAME_WIDTH).clip_text(false));
}

pub fn remove_button(ui: &mut Ui) -> bool {
    ui.small_button(tr("input.remove_mark"))
        .on_hover_text(tr("input.remove"))
        .clicked()
}

/// Small button with a triangle that points up or down. The triangle is
/// drawn, so that it does not depend on the glyphs of a typeface.
pub fn step_button(ui: &mut Ui, upwards: bool, enabled: bool) -> Response {
    let button = egui::Button::new("").small().min_size(STEP_BUTTON);
    let response = ui.add_enabled(enabled, button);
    let color = match enabled {
        true => ui.visuals().text_color(),
        false => ui.visuals().weak_text_color(),
    };
    let center = response.rect.center();
    let tip = if upwards { -STEP_MARK.y } else { STEP_MARK.y };
    let corners = vec![
        center + egui::vec2(0.0, tip),
        center + egui::vec2(STEP_MARK.x, -tip),
        center + egui::vec2(-STEP_MARK.x, -tip),
    ];
    ui.painter().add(egui::Shape::convex_polygon(
        corners,
        color,
        egui::Stroke::NONE,
    ));
    response
}

pub fn add_button(ui: &mut Ui) -> bool {
    ui.button(tr("input.add")).clicked()
}

/// Removes the row whose remove button was clicked in this frame.
pub fn apply_removal<T>(rows: &mut Vec<T>, removed: Option<usize>) {
    if let Some(index) = removed {
        rows.remove(index);
    }
}
