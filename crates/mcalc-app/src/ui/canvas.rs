// MCalc - crates/mcalc-app/src/ui/canvas.rs
// Drawing means shared by the 3D view: colours, strokes, labels, markers.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Stroke, Visuals};

use super::solid::Tint;

const BODY_OPACITY: u8 = 96;
pub const LABEL_SIZE: f32 = 12.0;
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
