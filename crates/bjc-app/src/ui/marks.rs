// BoltJointCheck - crates/bjc-app/src/ui/marks.rs
// Arrows and tags that the 3D view draws on top of the model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The marks are drawn in points of the surface, so that a shaft and its
//! head keep their thickness whatever the size of the joint and the zoom.
//! An arrow that runs along the line of sight has no length on the surface;
//! it is drawn as the usual ring with a dot or a cross.

use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, TextFormat, Vec2,
};

use super::camera::Projection;
use super::canvas::LABEL_SIZE;
use crate::markup::{self, Level};
use crate::texts::format_number;

pub const HEAD_LENGTH: f32 = 12.0;
const HEAD_WIDTH: f32 = 9.0;
pub const SHAFT_WIDTH: f32 = 2.5;
/// An arrow shorter than this on the surface counts as seen along its
/// length.
pub const SHORTEST: f32 = 7.0;
const RING_RADIUS: f32 = 5.0;
const DOT_RADIUS: f32 = 1.8;
/// Space between a tag and its backdrop.
const TAG_MARGIN: f32 = 2.0;
const TAG_OPACITY: u8 = 200;

/// Filled head with its tip at `tip` that points along `along`.
pub fn head(painter: &Painter, tip: Pos2, along: Vec2, color: Color32) {
    let unit = along.normalized();
    let across = Vec2::new(-unit.y, unit.x) * (HEAD_WIDTH / 2.0);
    let base = tip - unit * HEAD_LENGTH;
    let corners = vec![tip, base + across, base - across];
    painter.add(Shape::convex_polygon(corners, color, Stroke::NONE));
}

/// Arrow seen along its length: a ring with a dot while it points at the
/// eye, a ring with a cross while it points away.
pub fn end_on(painter: &Painter, at: Pos2, at_eye: bool, color: Color32) {
    let stroke = Stroke::new(SHAFT_WIDTH * 0.7, color);
    painter.circle_stroke(at, RING_RADIUS, stroke);
    if at_eye {
        painter.circle_filled(at, DOT_RADIUS, color);
        return;
    }
    let reach = RING_RADIUS * std::f32::consts::FRAC_1_SQRT_2;
    for across in [Vec2::new(reach, reach), Vec2::new(reach, -reach)] {
        painter.line_segment([at - across, at + across], stroke);
    }
}

/// Straight arrow from the model point `tail` to the model point `tip`.
pub fn arrow(
    painter: &Painter,
    projection: &Projection,
    tail: [f64; 3],
    tip: [f64; 3],
    color: Color32,
) {
    let from = projection.point(tail);
    let to = projection.point(tip);
    let shaft = to - from;
    let length = shaft.length();
    if length < SHORTEST {
        let at_eye = projection.depth(tip) > projection.depth(tail);
        end_on(painter, from, at_eye, color);
        return;
    }
    // The shaft ends inside the head, so that the tip stays sharp.
    let covered = (HEAD_LENGTH * 0.8).min(length);
    let end = to - shaft / length * covered;
    painter.line_segment([from, end], Stroke::new(SHAFT_WIDTH, color));
    head(painter, to, shaft, color);
}

/// Line through `points` with a head at its end, for the arc of a moment.
pub fn curved_arrow(painter: &Painter, points: &[Pos2], color: Color32) {
    let [.., before, last] = points else {
        return;
    };
    let line = Shape::line(points.to_vec(), Stroke::new(SHAFT_WIDTH, color));
    painter.add(line);
    let along = *last - *before;
    if along.length() > f32::EPSILON {
        let tip = *last + along.normalized() * (HEAD_LENGTH * 0.6);
        head(painter, tip, along, color);
    }
}

/// Value beside a mark: whole from 100 on, with one or two decimals below.
pub fn number(value: f64) -> String {
    let decimals = match value.abs() {
        size if size >= 100.0 => 0,
        size if size >= 10.0 => 1,
        _ => 2,
    };
    format_number(value, decimals)
}

/// The text laid out with its subscripts and superscripts.
fn job(text: &str, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    for run in markup::runs(text) {
        let valign = match run.level {
            Level::Super => Align::TOP,
            Level::Base | Level::Sub => Align::BOTTOM,
        };
        let format = TextFormat {
            font_id: FontId::proportional(LABEL_SIZE * run.level.scale()),
            color,
            valign,
            ..Default::default()
        };
        job.append(&run.text, 0.0, format);
    }
    job
}

/// Size of the text of a tag on the surface.
pub fn tag_size(painter: &Painter, text: &str) -> Vec2 {
    painter.layout_job(job(text, Color32::WHITE)).size()
}

/// Area that `tag` covers with the same arguments.
pub fn tag_area(painter: &Painter, position: Pos2, anchor: Align2, text: &str) -> Rect {
    anchor
        .anchor_size(position, tag_size(painter, text))
        .expand(TAG_MARGIN)
}

/// Text with formula symbols on a backdrop that keeps it readable in front
/// of the model. `anchor` is the corner or edge of the text that lies at
/// `position`. The result is the area that the tag covers.
pub fn tag(
    painter: &Painter,
    backdrop: Color32,
    position: Pos2,
    anchor: Align2,
    text: &str,
    color: Color32,
) -> Rect {
    let galley = painter.layout_job(job(text, color));
    let rect = anchor.anchor_size(position, galley.size());
    let [red, green, blue, _] = backdrop.to_array();
    let fill = Color32::from_rgba_unmultiplied(red, green, blue, TAG_OPACITY);
    let covered = rect.expand(TAG_MARGIN);
    painter.rect_filled(covered, 2.0, fill);
    painter.galley(rect.min, galley, color);
    covered
}
