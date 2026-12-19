// BoltJointCheck - crates/bjc-app/src/ui/eccentric_sketch.rs
// Section through an eccentric bolting point that shows where the distances are measured.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The section lies in the plane through the bolt axis and the line of the
//! load; the side of the load is on the right. Two plates meet in the
//! interface, the bolt runs through them, arrows mark the load and a
//! dashed line the middle of the interface. Dimension lines carry the
//! names of the input rows.

use bjc_core::calc::single::eccentric_layout::Found;
use bjc_core::eccentric::Eccentric;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Sense, Shape, Stroke, Ui};

use crate::i18n::tr;

const WIDTH: f32 = 360.0;
const HEIGHT: f32 = 170.0;
const MARGIN: f32 = 34.0;
/// Height of each plate in points.
const PLATE: f32 = 32.0;
const ARROW: f32 = 26.0;
const TEXT_SIZE: f32 = 11.0;

/// Places distances along the section in the view.
struct Scale {
    left: f32,
    origin: f64,
    factor: f32,
}

impl Scale {
    fn x(&self, distance: f64) -> f32 {
        self.left + ((distance - self.origin) as f32) * self.factor
    }
}

fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2, stroke: Stroke) {
    painter.line_segment([from, to], stroke);
    let direction = (to - from).normalized();
    let side = direction.rot90() * 4.0;
    let back = to - direction * 8.0;
    let head = vec![to, back + side, back - side];
    painter.add(Shape::convex_polygon(head, stroke.color, Stroke::NONE));
}

/// Dimension line from `from` to `to` at the height `y` with its text.
fn dimension(painter: &egui::Painter, [from, to]: [f32; 2], y: f32, text: &str, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    painter.line_segment([Pos2::new(from, y), Pos2::new(to, y)], stroke);
    for x in [from, to] {
        painter.line_segment([Pos2::new(x, y - 4.0), Pos2::new(x, y + 4.0)], stroke);
    }
    let font = FontId::proportional(TEXT_SIZE);
    let middle = Pos2::new((from + to) / 2.0, y - 2.0);
    painter.text(middle, Align2::CENTER_BOTTOM, text, font, color);
}

/// The sketch for the values `values`; empty values take what the joint
/// gives in `found`, else a plain start.
pub fn show(ui: &mut Ui, values: &Eccentric, found: Found, hole: f64) {
    let edges = found.edges.unwrap_or([hole, hole]);
    let edge_load = values.edge_load.unwrap_or(edges[0]).max(hole / 2.0);
    let edge_far = values.edge_far.unwrap_or(edges[1]).max(hole / 2.0);
    let load = values.load_distance.or(found.load_distance).unwrap_or(0.0);
    let middle = match values.offset {
        Some(offset) => -offset,
        None => (edge_load - edge_far) / 2.0,
    };
    let low = -edge_far;
    let high = edge_load.max(load);
    let (response, painter) = ui.allocate_painter(egui::vec2(WIDTH, HEIGHT), Sense::hover());
    let rect = response.rect;
    let span = (high - low).max(1.0);
    let scale = Scale {
        left: rect.left() + MARGIN,
        origin: low,
        factor: (WIDTH - 2.0 * MARGIN) / span as f32,
    };
    let visuals = ui.visuals();
    let ink = visuals.text_color();
    let weak = visuals.weak_text_color();
    let fill = visuals.faint_bg_color;
    let joint = rect.center().y;
    let plates = egui::Rect::from_x_y_ranges(
        scale.x(low)..=scale.x(edge_load),
        joint - PLATE..=joint + PLATE,
    );
    painter.rect_filled(plates, 0.0, fill);
    painter.rect_stroke(plates, 0.0, Stroke::new(1.0, ink), egui::StrokeKind::Inside);
    painter.line_segment(
        [
            Pos2::new(plates.left(), joint),
            Pos2::new(plates.right(), joint),
        ],
        Stroke::new(2.0, ink),
    );
    let half = (hole / 2.0) as f32 * scale.factor;
    let bolt_x = scale.x(0.0);
    let bolt = egui::Rect::from_x_y_ranges(
        bolt_x - half..=bolt_x + half,
        joint - PLATE - 8.0..=joint + PLATE + 8.0,
    );
    painter.rect_filled(bolt, 0.0, weak);
    painter.rect_stroke(bolt, 0.0, Stroke::new(1.0, ink), egui::StrokeKind::Inside);
    let foot = Pos2::new(bolt.right() + 4.0, plates.bottom() + 2.0);
    let small = FontId::proportional(TEXT_SIZE);
    painter.text(
        foot,
        Align2::LEFT_TOP,
        tr("eccentric.sketch_bolt"),
        small,
        ink,
    );
    let dashed = Shape::dashed_line(
        &[
            Pos2::new(scale.x(middle), joint - PLATE - 10.0),
            Pos2::new(scale.x(middle), joint + PLATE + 10.0),
        ],
        Stroke::new(1.0, ink),
        6.0,
        4.0,
    );
    painter.extend(dashed);
    let font = FontId::proportional(TEXT_SIZE);
    let top = Pos2::new(scale.x(middle), joint - PLATE - 12.0);
    painter.text(
        top,
        Align2::CENTER_BOTTOM,
        tr("eccentric.sketch_middle"),
        font.clone(),
        ink,
    );
    let load_x = scale.x(load);
    let red = Color32::from_rgb(200, 60, 40);
    let stroke = Stroke::new(2.0, red);
    arrow(
        &painter,
        Pos2::new(load_x, joint - PLATE),
        Pos2::new(load_x, joint - PLATE - ARROW),
        stroke,
    );
    arrow(
        &painter,
        Pos2::new(load_x, joint + PLATE),
        Pos2::new(load_x, joint + PLATE + ARROW),
        stroke,
    );
    let label = Pos2::new(load_x + 4.0, joint - PLATE - ARROW);
    painter.text(
        label,
        Align2::LEFT_TOP,
        tr("eccentric.sketch_load"),
        font,
        red,
    );
    let below = rect.bottom() - 6.0;
    dimension(
        &painter,
        [bolt_x, scale.x(edge_load)],
        below,
        tr("eccentric.sketch_edge_load"),
        ink,
    );
    dimension(
        &painter,
        [scale.x(low), bolt_x],
        below,
        tr("eccentric.sketch_edge_far"),
        ink,
    );
    dimension(
        &painter,
        [bolt_x, load_x],
        rect.top() + 14.0,
        tr("eccentric.sketch_distance"),
        red,
    );
}
