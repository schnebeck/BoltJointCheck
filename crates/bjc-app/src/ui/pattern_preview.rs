// BoltJointCheck - crates/bjc-app/src/ui/pattern_preview.rs
// Top view of a bolt pattern under way, drawn over the bodies and the other bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The view follows the report sketch: z runs to the right, x upwards.

use bjc_core::fastener::Fastener;
use bjc_core::model::{Body, Bolt, Joint, Pattern};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui};

use crate::report::sketch;

/// Edge of the square view in points.
const SIZE: f32 = 300.0;
const MARGIN: f32 = 18.0;
/// Smallest radius of a bolt mark in points.
const MARK_RADIUS: f32 = 4.0;
/// Free space around a single point in millimetres of the model.
const PADDING: f64 = 10.0;
/// Largest pattern whose bolts carry their numbers.
const NUMBERED: usize = 40;
const NUMBER_SIZE: f32 = 10.0;

/// Lower and upper corner in (z, x) of everything that is drawn.
fn bounds(context: Option<&sketch::Sketch>, bolts: &[Bolt]) -> [[f64; 2]; 2] {
    let start = context.map(|sketch| [sketch.min, sketch.max]);
    let mut span = start.unwrap_or([[f64::MAX; 2], [f64::MIN; 2]]);
    for bolt in bolts {
        let radius = bolt.diameter / 2.0;
        let point = [bolt.z, bolt.x];
        for axis in 0..2 {
            span[0][axis] = span[0][axis].min(point[axis] - radius);
            span[1][axis] = span[1][axis].max(point[axis] + radius);
        }
    }
    if span[0][0] > span[1][0] {
        return [[-PADDING; 2], [PADDING; 2]];
    }
    [
        span[0].map(|low| low - PADDING),
        span[1].map(|high| high + PADDING),
    ]
}

/// Maps model points (z, x) into the view with one scale for both axes.
struct Frame {
    rect: Rect,
    middle: [f64; 2],
    scale: f64,
}

impl Frame {
    fn new(rect: Rect, span: [[f64; 2]; 2]) -> Frame {
        let width = span[1][0] - span[0][0];
        let height = span[1][1] - span[0][1];
        let room = f64::from(SIZE - 2.0 * MARGIN);
        Frame {
            rect,
            middle: [
                (span[0][0] + span[1][0]) / 2.0,
                (span[0][1] + span[1][1]) / 2.0,
            ],
            scale: room / width.max(height),
        }
    }

    fn point(&self, model: [f64; 2]) -> Pos2 {
        let right = (model[0] - self.middle[0]) * self.scale;
        let up = (model[1] - self.middle[1]) * self.scale;
        let center = self.rect.center();
        Pos2::new(center.x + right as f32, center.y - up as f32)
    }
}

/// Bodies, fastener types and the other patterns of the joint.
pub type Around<'a> = (&'a [Body], &'a [Fastener], &'a [Pattern]);

/// Draws the bodies and the bolts of the other patterns as outlines and the
/// bolts of `draft` as filled marks with their numbers.
pub fn show(ui: &mut Ui, (bodies, fasteners, others): Around, draft: &Pattern) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(SIZE, SIZE), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, ui.visuals().extreme_bg_color);
    let around = Joint {
        bodies: bodies.to_vec(),
        fasteners: fasteners.to_vec(),
        patterns: others.to_vec(),
        ..Joint::default()
    };
    let context = sketch::top_view(&around);
    let bolts = draft.bolts(fasteners);
    let frame = Frame::new(rect, bounds(context.as_ref(), &bolts));
    let line = Stroke::new(1.0, ui.visuals().weak_text_color());
    for outline in context.iter().flat_map(|sketch| &sketch.outlines) {
        let points = outline.iter().map(|point| frame.point(*point)).collect();
        painter.add(Shape::closed_line(points, line));
    }
    let fill: Color32 = ui.visuals().hyperlink_color;
    let text = ui.visuals().strong_text_color();
    for (index, bolt) in bolts.iter().enumerate() {
        let center = frame.point([bolt.z, bolt.x]);
        let radius = ((bolt.diameter / 2.0 * frame.scale) as f32).max(MARK_RADIUS);
        painter.circle_filled(center, radius, fill);
        if bolts.len() <= NUMBERED {
            let corner = center + egui::vec2(radius, -radius);
            let number = (index + 1).to_string();
            let font = FontId::proportional(NUMBER_SIZE);
            painter.text(corner, Align2::LEFT_BOTTOM, number, font, text);
        }
    }
}
