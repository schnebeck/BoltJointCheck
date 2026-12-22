// BoltJointCheck - crates/bjc-app/src/ui/bolt_marks.rs
// Axial loads of the bolts as arrows at the heads, with a colour scale.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! An arrow stands on every head along the bolt axis. Tension points away
//! from the head, compression points at it. The length grows with the
//! amount of the load; the colour places the signed value between the
//! smallest and the largest load of the joint, and a scale at the edge of
//! the view names these values.

use eframe::egui::{Align2, Color32, Painter, Pos2, Rect, Stroke, Vec2, Visuals};

use super::camera::Projection;
use super::scene::BoltMark;
use super::{marks, tag_places};
use crate::bolt_loads::BoltLoads;
use crate::i18n::{fill, tr};

/// Longest arrow as a share of the mark unit.
pub const ARROW_SHARE: f64 = 0.3;
const SMALLEST: f64 = 0.35;
/// Loads below this share of the largest amount are drawn as a dot.
const NEGLIGIBLE: f64 = 1e-6;
/// Up to this number of bolts every arrow carries its value; beyond it
/// only the smallest and the largest load do.
const TAG_LIMIT: usize = 16;
const SCALE_TAG_OFFSET: Vec2 = Vec2::new(7.0, 0.0);
const DOT_RADIUS: f32 = 3.0;
/// Colours from the smallest to the largest value.
const RAMP: [[u8; 3]; 5] = [
    [58, 110, 235],
    [48, 190, 215],
    [96, 205, 96],
    [238, 212, 56],
    [236, 66, 54],
];
/// Size of the scale; a low view shortens it.
const SCALE_SIZE: Vec2 = Vec2::new(14.0, 120.0);
/// Height of the title above the scale.
const SCALE_TITLE: f32 = 28.0;
const SCALE_CORNER: Vec2 = Vec2::new(-76.0, -34.0);
const SCALE_STEPS: usize = 24;
/// Brightness of the text of a tag on a light ground, as a share of its
/// colour.
const LIGHT_GROUND_SHARE: f32 = 0.55;

/// Colour at the share `place` between 0 and 1 of the ramp.
pub fn ramp(place: f64) -> Color32 {
    let scaled = place.clamp(0.0, 1.0) * (RAMP.len() - 1) as f64;
    let lower = (scaled.floor() as usize).min(RAMP.len() - 2);
    let blend = scaled - lower as f64;
    let mix = |channel: usize| {
        let from = f64::from(RAMP[lower][channel]);
        let to = f64::from(RAMP[lower + 1][channel]);
        (from + (to - from) * blend).round() as u8
    };
    Color32::from_rgb(mix(0), mix(1), mix(2))
}

/// Colour of the text of a tag: on a light ground the colour of the ramp
/// is darkened, as its yellow and cyan are hard to read there.
pub fn text_color(color: Color32, dark_ground: bool) -> Color32 {
    if dark_ground {
        return color;
    }
    let darker = |channel: u8| (f32::from(channel) * LIGHT_GROUND_SHARE) as u8;
    Color32::from_rgb(darker(color.r()), darker(color.g()), darker(color.b()))
}

/// Smallest and largest value.
fn range(values: &[f64]) -> [f64; 2] {
    let low = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    [low, high]
}

/// Share of `value` between the ends of the range; the middle while all
/// values are equal.
fn place(value: f64, [low, high]: [f64; 2]) -> f64 {
    if high > low {
        (value - low) / (high - low)
    } else {
        0.5
    }
}

/// Ends of the arrow of a load at the head top `top`: tail and tip in model
/// coordinates. Nothing for a load that is negligible beside `largest`.
pub fn ends(top: [f64; 3], value: f64, largest: f64, unit: f64) -> Option<[[f64; 3]; 2]> {
    if largest <= 0.0 || value.abs() <= NEGLIGIBLE * largest {
        return None;
    }
    let share = SMALLEST + (1.0 - SMALLEST) * value.abs() / largest;
    let far = [top[0], top[1] + ARROW_SHARE * unit * share, top[2]];
    Some(if value > 0.0 { [top, far] } else { [far, top] })
}

/// The colour bar at the lower right of the `surface`.
fn scale_bar(surface: Rect) -> Rect {
    let corner = surface.right_bottom() + SCALE_CORNER;
    let room = (surface.height() + SCALE_CORNER.y - SCALE_TITLE).max(1.0);
    let size = Vec2::new(SCALE_SIZE.x, SCALE_SIZE.y.min(room));
    Rect::from_min_size(corner - size, size)
}

/// Area of the scale with its title and values.
pub fn scale_area(surface: Rect) -> Rect {
    let top = scale_bar(surface).left_top() - Vec2::new(0.0, SCALE_TITLE);
    Rect::from_min_max(top, surface.right_bottom())
}

fn scale(painter: &Painter, visuals: &Visuals, loads: &BoltLoads, span: [f64; 2]) {
    let bar = scale_bar(painter.clip_rect());
    let step = bar.height() / SCALE_STEPS as f32;
    for index in 0..SCALE_STEPS {
        let share = (index as f64 + 0.5) / SCALE_STEPS as f64;
        let top = bar.bottom() - step * (index + 1) as f32;
        let piece = Rect::from_min_size(Pos2::new(bar.left(), top), Vec2::new(bar.width(), step));
        painter.rect_filled(piece, 0.0, ramp(share));
    }
    let backdrop = visuals.extreme_bg_color;
    let color = visuals.text_color();
    let title = fill("view.bolt_scale", &[tr(loads.symbol)]);
    let above = bar.left_top() + Vec2::new(0.0, -6.0);
    marks::tag(painter, backdrop, above, Align2::LEFT_BOTTOM, &title, color);
    let named = [
        (bar.right_top(), span[1]),
        (bar.right_center(), (span[0] + span[1]) / 2.0),
        (bar.right_bottom(), span[0]),
    ];
    for (at, value) in named {
        let text = marks::number(value);
        let anchor = Align2::LEFT_CENTER;
        marks::tag(
            painter,
            backdrop,
            at + SCALE_TAG_OFFSET,
            anchor,
            &text,
            color,
        );
    }
}

/// Whether every bolt gets a tag; among many bolts only the ends of the
/// range do.
pub fn tags_all(loads: &BoltLoads) -> bool {
    loads.values.len() <= TAG_LIMIT
}

/// Draws the loads at the heads `heads`, which follow the order of the
/// values, and the scale. The tags keep clear of the areas `taken` and of
/// each other; the largest loads choose their places first.
pub fn paint(
    painter: &Painter,
    visuals: &Visuals,
    projection: &Projection,
    heads: &[BoltMark],
    (loads, unit): (&BoltLoads, f64),
    mut taken: Vec<Rect>,
) {
    let span = range(&loads.values);
    let largest = span[0].abs().max(span[1].abs());
    let tag_all = tags_all(loads);
    scale(painter, visuals, loads, span);
    let mut tags = Vec::new();
    for (head, value) in heads.iter().zip(&loads.values) {
        let color = ramp(place(*value, span));
        let far = match ends(head.top, *value, largest, unit) {
            Some([tail, tip]) => {
                marks::arrow(painter, projection, tail, tip, color);
                // The value stands at the end away from the head.
                let end = if *value > 0.0 { tip } else { tail };
                projection.point(end)
            }
            None => {
                let at = projection.point(head.top);
                painter.circle_filled(at, DOT_RADIUS, color);
                at
            }
        };
        if tag_all || *value == span[0] || *value == span[1] {
            // The tag covers the name at the head, so it carries the name.
            let load = marks::number(*value);
            let text = fill("view.bolt_load", &[&head.name, &load]);
            tags.push((far, value.abs(), text, color));
        }
    }
    tags.sort_by(|one, other| other.1.total_cmp(&one.1));
    let backdrop = visuals.extreme_bg_color;
    for (far, _, text, color) in tags {
        let size = marks::tag_size(painter, &text);
        let area = tag_places::free(far, size, &taken, painter.clip_rect());
        if let Some(end) = tag_places::leader(far, area) {
            painter.line_segment([far, end], Stroke::new(1.0, color));
        }
        let anchor = Align2::LEFT_TOP;
        let color = text_color(color, visuals.dark_mode);
        taken.push(marks::tag(
            painter, backdrop, area.min, anchor, &text, color,
        ));
    }
}
