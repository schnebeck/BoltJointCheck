// BoltJointCheck - crates/bjc-app/src/ui/mesh_legend.rs
// Colour scale and deformation factor of the mesh in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! In the upper left corner, away from the scale of the bolt loads: the
//! quantity with its unit and the load step, the colour bar from zero to
//! the top of the scale, and the factor of a magnified deformation. A
//! clipped scale marks its top with a greater-or-equal sign and names the largest value below
//! the bar. The state of the interfaces has a swatch for each state.

use eframe::egui::{Align2, Color32, Painter, Pos2, Rect, Vec2, Visuals};

use super::bolt_marks::ramp;
use super::marks;
use super::mesh_colors::{Scale, OPEN, SLIDING, STICKING};
use super::mesh_view::{Coloring, STEPS};
use crate::i18n::{fill, tr};
use crate::texts::format_number;

const BAR_SIZE: Vec2 = Vec2::new(14.0, 120.0);
/// Lowest bar of a view with little height.
const BAR_LOWEST: f32 = 40.0;
/// Height kept free at the bottom of the view for the axis cross, and
/// below the bar for the largest value and the swatch of open pairs.
const AXIS_ROOM: f32 = 104.0;
const TAIL_ROOM: f32 = 48.0;
const SWATCH: Vec2 = Vec2::new(14.0, 14.0);
/// Upper left corner of the legend from that of the view.
const CORNER: Vec2 = Vec2::new(12.0, 12.0);
const BAR_STEPS: usize = 24;
const TAG_OFFSET: Vec2 = Vec2::new(7.0, 0.0);
const LINE_GAP: f32 = 6.0;
/// Relative excess of the largest value over the top of a clipped scale.
const CLIPPED: f64 = 1e-6;
/// Significant digits of the top of the scale, and the most decimals.
const DIGITS: i32 = 3;
const MOST_DECIMALS: i32 = 6;

/// What the legend names.
pub struct Legend {
    pub coloring: Coloring,
    pub scale: Scale,
    pub step: usize,
    /// Factor of the deformation; zero for the places of the mesh.
    pub factor: f64,
}

/// Key of the name of the quantity with its unit; none for the parts.
pub fn unit_key(coloring: Coloring) -> Option<&'static str> {
    match coloring {
        Coloring::Parts => None,
        Coloring::Displacement => Some("view.legend_displacement"),
        Coloring::Stress => Some("view.legend_stress"),
        Coloring::Pressure => Some("view.legend_pressure"),
        Coloring::Contact => Some("view.legend_contact"),
    }
}

/// Decimals that give the top of the scale `top` three significant digits;
/// the other numbers of the scale take as many.
pub fn decimals(top: f64) -> usize {
    if !(top.is_finite() && top > 0.0) {
        return 0;
    }
    let wanted = DIGITS - 1 - top.log10().floor() as i32;
    wanted.clamp(0, MOST_DECIMALS) as usize
}

/// Writes the lines of text from `at` downwards; returns the place below.
fn lines(
    painter: &Painter,
    (backdrop, color): (Color32, Color32),
    at: Pos2,
    lines: &[String],
) -> Pos2 {
    let mut at = at;
    for line in lines {
        marks::tag(painter, backdrop, at, Align2::LEFT_TOP, line, color);
        at.y += marks::tag_size(painter, line).y + LINE_GAP;
    }
    at
}

/// A coloured square with its name; returns the place below.
fn swatch(
    painter: &Painter,
    colors: (Color32, Color32),
    at: Pos2,
    (tint, key): (Color32, &'static str),
) -> Pos2 {
    let square = Rect::from_min_size(at, SWATCH);
    painter.rect_filled(square, 2.0, tint);
    let (backdrop, color) = colors;
    let place = square.right_center() + TAG_OFFSET;
    marks::tag(
        painter,
        backdrop,
        place,
        Align2::LEFT_CENTER,
        tr(key),
        color,
    );
    Pos2::new(at.x, square.bottom() + LINE_GAP)
}

/// The colour bar from `span[0]` to `span[1]`; returns the place below.
fn bar(
    painter: &Painter,
    colors: (Color32, Color32),
    at: Pos2,
    (span, clipped): ([f64; 2], bool),
) -> Pos2 {
    let (backdrop, color) = colors;
    // The bar gives way in a low view, so the lines below it stay clear
    // of the axis cross in the lower left corner.
    let room = painter.clip_rect().bottom() - AXIS_ROOM - TAIL_ROOM - at.y;
    let height = room.clamp(BAR_LOWEST, BAR_SIZE.y);
    let bar = Rect::from_min_size(at, Vec2::new(BAR_SIZE.x, height));
    let step = bar.height() / BAR_STEPS as f32;
    for index in 0..BAR_STEPS {
        let share = (index as f64 + 0.5) / BAR_STEPS as f64;
        let top = bar.bottom() - step * (index + 1) as f32;
        let piece = Rect::from_min_size(Pos2::new(bar.left(), top), Vec2::new(bar.width(), step));
        painter.rect_filled(piece, 0.0, ramp(share));
    }
    let [low, high] = span;
    let places = decimals(high);
    let top = format_number(high, places);
    let top = if clipped {
        format!("\u{2265} {top}")
    } else {
        top
    };
    let named = [
        (bar.right_top(), top),
        (
            bar.right_center(),
            format_number((low + high) / 2.0, places),
        ),
        (bar.right_bottom(), format_number(low, places)),
    ];
    for (place, text) in named {
        marks::tag(
            painter,
            backdrop,
            place + TAG_OFFSET,
            Align2::LEFT_CENTER,
            &text,
            color,
        );
    }
    Pos2::new(at.x, bar.bottom() + 2.0 * LINE_GAP)
}

pub fn legend(painter: &Painter, visuals: &Visuals, legend: &Legend) {
    if legend.scale == Scale::Parts && legend.factor <= 0.0 {
        return;
    }
    let colors = (visuals.extreme_bg_color, visuals.text_color());
    let corner = painter.clip_rect().left_top() + CORNER;
    let mut text: Vec<String> = unit_key(legend.coloring)
        .map(tr)
        .map(str::to_owned)
        .into_iter()
        .collect();
    text.push(tr(STEPS[legend.step.min(STEPS.len() - 1)]).to_owned());
    if legend.factor > 0.0 {
        text.push(fill("view.legend_factor", &[&marks::number(legend.factor)]));
    }
    let mut at = lines(painter, colors, corner, &text);
    match legend.scale {
        Scale::Parts => {}
        Scale::Ramp {
            span,
            largest,
            basis,
        } => {
            let named = fill("view.legend_basis", &[tr(basis.key())]);
            at = lines(painter, colors, at, &[named]);
            let clipped = largest > span[1] * (1.0 + CLIPPED);
            at = bar(
                painter,
                colors,
                at + Vec2::new(0.0, LINE_GAP),
                (span, clipped),
            );
            if clipped {
                let note = format_number(largest, decimals(span[1]));
                let note = fill("view.legend_largest", &[&note]);
                at = lines(painter, colors, at, &[note]);
            }
            if legend.coloring == Coloring::Pressure {
                swatch(painter, colors, at, (OPEN, "view.contact_open"));
            }
        }
        Scale::States => {
            let states = [
                (STICKING, "view.contact_sticking"),
                (SLIDING, "view.contact_sliding"),
                (OPEN, "view.contact_open"),
            ];
            for state in states {
                at = swatch(painter, colors, at, state);
            }
        }
    }
}
