// BoltJointCheck - crates/bjc-app/src/ui/moment_marks.rs
// Moments of the loads in the 3D view: arc and vector together.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A moment shows as two marks at once: an arc about its axis that turns
//! the way the moment does, and a thin vector along the axis with two heads
//! at its tip, right-handed. Seen from the edge of its plane the arc is a
//! line, and the vector shows its full length across it; seen along the
//! axis the vector is a ring with a dot or a cross, and the arc is a full
//! circle; in between both read.
//!
//! Both marks grow about their centre on the surface until the arc spans at
//! least `SMALLEST_RADIUS` points, so that the heads, which keep their size
//! in points, never swamp them. The value stands beside the tip of the
//! vector on the side away from the middle of the model and moves outwards
//! in steps until it covers no arc, no line, no bolt head and no other
//! value.

use eframe::egui::{Align, Align2, Color32, Painter, Pos2, Rect, Stroke, Vec2};

use super::camera::Projection;
use super::load_marks::Scale;
use super::marks::{self, HEAD_LENGTH, SHORTEST};

const VECTOR_WIDTH: f32 = 1.6;
const SMALLEST_RADIUS: f32 = 22.0;
const GAP: f32 = 6.0;
const STEP: f32 = 10.0;
const TRIES: usize = 14;
/// Turns off the direction away from the model, in radians, in the order
/// they are tried.
const TURNS: [f32; 5] = [0.0, 0.6, -0.6, 1.2, -1.2];
const LEADER_WIDTH: f32 = 1.0;
/// Depth of the leader end inside the frame of the value.
const TAG_INSET: f32 = 3.0;
/// Points per straight line that a value must not cover.
const LINE_SAMPLES: usize = 12;
/// Area of a bolt head and its name, relative to the top of the head.
const HEAD_AREA: [Vec2; 2] = [Vec2::new(-8.0, -22.0), Vec2::new(40.0, 8.0)];

/// What the values of the moments have to keep clear of.
pub struct Room<'a> {
    /// Middle of the model on the surface.
    pub middle: Pos2,
    /// Tops of the bolt heads on the surface.
    pub heads: &'a [Pos2],
    /// Areas of the values drawn so far.
    pub taken: Vec<Rect>,
    /// Points along the lines and arcs drawn so far.
    pub lines: Vec<Pos2>,
}

impl Room<'_> {
    /// Keeps the values clear of the straight line from `from` to `to`.
    pub fn block_line(&mut self, [from, to]: [Pos2; 2]) {
        let sample = |at: usize| from + (to - from) * (at as f32 / LINE_SAMPLES as f32);
        self.lines.extend((0..=LINE_SAMPLES).map(sample));
    }
}

/// Corner of a value that lies at its anchor point, so that the value
/// extends along `away`.
pub fn anchor_for(away: Vec2) -> Align2 {
    let across = if away.x >= 0.0 {
        Align::LEFT
    } else {
        Align::RIGHT
    };
    let upright = if away.y <= 0.0 {
        Align::BOTTOM
    } else {
        Align::TOP
    };
    Align2([across, upright])
}

/// Thin straight vector with two heads at its tip; seen along its length a
/// ring with a dot or a cross at `middle`.
fn vector(
    painter: &Painter,
    [from, to]: [Pos2; 2],
    (middle, at_eye): (Pos2, bool),
    color: Color32,
) {
    let shaft = to - from;
    let length = shaft.length();
    if length < SHORTEST {
        marks::end_on(painter, middle, at_eye, color);
        return;
    }
    let along = shaft / length;
    let end = to - along * (HEAD_LENGTH * 0.8).min(length);
    painter.line_segment([from, end], Stroke::new(VECTOR_WIDTH, color));
    marks::head(painter, to, shaft, color);
    if length >= 2.0 * HEAD_LENGTH + SHORTEST {
        marks::head(painter, to - along * (HEAD_LENGTH * 0.85), shaft, color);
    }
}

/// Position, corner and distance of the value beside `tip`: the nearest
/// free place, tried in rings of growing distance and in each ring first
/// straight away from the middle of the model, then turned to either side.
fn place(size: Vec2, tip: Pos2, room: &Room) -> (Pos2, Align2, f32) {
    let away = tip - room.middle;
    let away = if away.length() > 1.0 {
        away.normalized()
    } else {
        Vec2::new(1.0, -1.0).normalized()
    };
    let head = |top: &Pos2| Rect::from_min_max(*top + HEAD_AREA[0], *top + HEAD_AREA[1]);
    let free = |rect: Rect| {
        !room.lines.iter().any(|point| rect.contains(*point))
            && !room.heads.iter().any(|top| rect.intersects(head(top)))
            && !room.taken.iter().any(|other| rect.intersects(*other))
    };
    let mut last = (tip + away * GAP, anchor_for(away), GAP);
    for step in 0..TRIES {
        let distance = GAP + STEP * step as f32;
        for turn in TURNS {
            let direction = Vec2::angled(away.angle() + turn);
            let anchor = anchor_for(direction);
            let position = tip + direction * distance;
            last = (position, anchor, distance);
            if free(anchor.anchor_size(position, size).expand(2.0)) {
                return last;
            }
        }
    }
    last
}

/// Thin line from the tip of the vector to the nearest edge of the value.
fn leader(painter: &Painter, tip: Pos2, value: Rect, color: Color32, room: &mut Room) {
    let end = value.shrink(TAG_INSET).clamp(tip);
    let start = tip + (end - tip).normalized() * HEAD_LENGTH * 0.5;
    painter.line_segment([start, end], Stroke::new(LEADER_WIDTH, color));
    room.block_line([start, end]);
}

/// Draws the moment part `part` about `center` with its value `text`.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    painter: &Painter,
    backdrop: Color32,
    projection: &Projection,
    scale: &Scale,
    (center, part): ([f64; 3], [f64; 3]),
    text: &str,
    color: Color32,
    room: &mut Room,
) {
    let (Some(arc), Some([tail, tip])) = (scale.arc(center, part), scale.axis(center, part)) else {
        return;
    };
    let middle = projection.point(center);
    let mut seen: Vec<Pos2> = arc.iter().map(|point| projection.point(*point)).collect();
    let mut ends = [projection.point(tail), projection.point(tip)];
    let reach = seen
        .iter()
        .map(|point| (*point - middle).length())
        .fold(0.0, f32::max);
    if reach > 0.0 && reach < SMALLEST_RADIUS {
        let grow = SMALLEST_RADIUS / reach;
        for point in seen.iter_mut().chain(ends.iter_mut()) {
            *point = middle + (*point - middle) * grow;
        }
    }
    marks::curved_arrow(painter, &seen, color);
    let at_eye = projection.depth(tip) > projection.depth(tail);
    vector(painter, ends, (middle, at_eye), color);
    room.lines.extend(seen);
    room.block_line(ends);
    let size = marks::tag_size(painter, text);
    let (position, anchor, distance) = place(size, ends[1], room);
    let covered = marks::tag(painter, backdrop, position, anchor, text, color);
    if distance > GAP {
        leader(painter, ends[1], covered, color, room);
    }
    room.taken.push(covered);
}
