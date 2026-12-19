// BoltJointCheck - crates/bjc-app/src/ui/canvas.rs
// Drawing means shared by the 3D view: colours, strokes, labels, markers.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{
    Align2, Color32, FontId, Painter, Pos2, Response, Sense, Stroke, StrokeKind, Ui, Vec2, Visuals,
};

use super::solid::Tint;
use crate::i18n::tr;

const BODY_OPACITY: u8 = 96;
pub const LABEL_SIZE: f32 = 12.0;
/// Edge length of the colour square of a body in the input tables.
const SWATCH_SIZE: f32 = 14.0;
const BODY_COLORS: [[u8; 3]; 4] = [
    [70, 130, 200],
    [90, 170, 110],
    [190, 150, 60],
    [160, 100, 180],
];

pub fn body_tint(index: usize) -> Tint {
    let [red, green, blue] = BODY_COLORS[index % BODY_COLORS.len()];
    [red, green, blue, BODY_OPACITY]
}

/// A filled square in the colour of the body `index` in the 3D view. It is
/// opaque: with the opacity of the translucent bodies the colours would
/// sink into the background of the table.
pub fn body_swatch(ui: &mut Ui, index: usize) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(SWATCH_SIZE), Sense::hover());
    let [red, green, blue, _] = body_tint(index);
    let fill = Color32::from_rgb(red, green, blue);
    let painter = ui.painter();
    painter.rect_filled(rect, 1.0, fill);
    painter.rect_stroke(rect, 1.0, outline(ui.visuals()), StrokeKind::Inside);
    response.on_hover_text(tr("input.body_color"))
}

/// The colour square of the body `index` followed by its name.
pub fn body_label(ui: &mut Ui, index: usize, name: &str) {
    ui.horizontal(|ui| {
        body_swatch(ui, index);
        ui.label(name);
    });
}

pub fn outline(visuals: &Visuals) -> Stroke {
    Stroke::new(1.2, visuals.strong_text_color())
}

pub fn thin(visuals: &Visuals) -> Stroke {
    Stroke::new(1.0, visuals.weak_text_color())
}

pub fn label(painter: &Painter, position: Pos2, anchor: Align2, text: &str, color: Color32) {
    painter.text(
        position,
        anchor,
        text,
        FontId::proportional(LABEL_SIZE),
        color,
    );
}
