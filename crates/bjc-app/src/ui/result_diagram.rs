// BoltJointCheck - crates/bjc-app/src/ui/result_diagram.rs
// The joint diagram among the results.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The panels of the report, enlarged to the size of the running text, side
//! by side or, where the view is too narrow, one below the other. The pointer
//! on the drawing brings up how to read it.

use eframe::egui::{self, Color32, Painter, Pos2, Sense, Stroke, TextStyle, Ui};

use super::cells;
use crate::i18n::tr;
use crate::joint_diagram::{Drawing, Ink, Panel, PANEL, WORD_SIZE};

const MM_PER_POINT: f32 = 25.4 / 72.0;
/// Room between both panels in millimetres of the drawing.
const GAP: f32 = 8.0;

/// Screen points per millimetre of the drawing: the words of the drawing
/// become as large as the running text.
fn scale(ui: &Ui) -> f32 {
    let text = TextStyle::Body.resolve(ui.style()).size;
    text / (WORD_SIZE * MM_PER_POINT)
}

fn colour(ui: &Ui, ink: Ink) -> Color32 {
    match ink.colour() {
        Some([red, green, blue]) => Color32::from_rgb(red, green, blue),
        None if ink == Ink::Guide => ui.visuals().weak_text_color(),
        None => ui.visuals().text_color(),
    }
}

fn panel(ui: &Ui, painter: &Painter, panel: &Panel, corner: Pos2, scale: f32) {
    let place = |at: [f32; 2]| corner + scale * egui::vec2(at[0], at[1]);
    for stroke in &panel.strokes {
        let width = stroke.width * MM_PER_POINT * scale;
        let line = Stroke::new(width.max(1.0), colour(ui, stroke.ink));
        painter.line_segment([place(stroke.from), place(stroke.to)], line);
    }
    let ink = ui.visuals().text_color();
    for word in &panel.words {
        let galley = painter.layout_job(cells::formula_job(ui, &word.text, ink));
        let mut at = place(word.at);
        if word.flush_right {
            at.x -= galley.size().x;
        }
        painter.galley(at, galley, ink);
    }
}

pub fn show(ui: &mut Ui, drawing: &Drawing) {
    cells::formula(ui, &drawing.caption);
    let scale = scale(ui);
    let [one, step] = [PANEL, PANEL.map(|side| side + GAP)];
    let visible = ui.clip_rect().right() - ui.cursor().left();
    let beside = scale * (one[0] + step[0]) <= visible;
    let step = match beside {
        true => scale * egui::vec2(step[0], 0.0),
        false => scale * egui::vec2(0.0, step[1]),
    };
    let size = scale * egui::vec2(one[0], one[1]) + step;
    let (response, painter) = ui.allocate_painter(size, Sense::hover());
    for (index, item) in drawing.panels.iter().enumerate() {
        let corner = response.rect.min + index as f32 * step;
        panel(ui, &painter, item, corner, scale);
    }
    cells::explained(response, Some(tr("diagram.hint")));
}
