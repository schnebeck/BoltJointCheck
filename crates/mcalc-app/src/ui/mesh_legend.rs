// MCalc - crates/mcalc-app/src/ui/mesh_legend.rs
// Colour scale and deformation factor of the mesh in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! In the upper left corner, away from the scale of the bolt loads: the
//! quantity with its unit and the load step, the colour bar from the
//! smallest to the largest value, and the factor of a magnified
//! deformation.

use eframe::egui::{Align2, Painter, Pos2, Rect, Vec2, Visuals};

use super::bolt_marks::ramp;
use super::marks;
use super::mesh_view::Coloring;
use crate::i18n::{fill, tr};

const BAR_SIZE: Vec2 = Vec2::new(14.0, 120.0);
/// Upper left corner of the legend from that of the view.
const CORNER: Vec2 = Vec2::new(12.0, 12.0);
const BAR_STEPS: usize = 24;
const TAG_OFFSET: Vec2 = Vec2::new(7.0, 0.0);
const STEPS: [&str; 2] = ["view.step_preload", "view.step_load"];

/// What the legend names.
pub struct Legend {
    /// The coloured quantity with the range of its values.
    pub quantity: Option<(Coloring, [f64; 2])>,
    pub step: usize,
    /// Factor of the deformation; zero for the places of the mesh.
    pub factor: f64,
}

fn unit_key(coloring: Coloring) -> &'static str {
    match coloring {
        Coloring::Stress => "view.legend_stress",
        _ => "view.legend_displacement",
    }
}

pub fn legend(painter: &Painter, visuals: &Visuals, legend: &Legend) {
    if legend.quantity.is_none() && legend.factor <= 0.0 {
        return;
    }
    let backdrop = visuals.extreme_bg_color;
    let color = visuals.text_color();
    let corner = painter.clip_rect().left_top() + CORNER;
    let mut lines = vec![tr(STEPS[legend.step.min(1)]).to_owned()];
    if let Some((coloring, _)) = legend.quantity {
        lines.insert(0, tr(unit_key(coloring)).to_owned());
    }
    if legend.factor > 0.0 {
        lines.push(fill("view.legend_factor", &[&marks::number(legend.factor)]));
    }
    let mut at = Pos2::new(corner.x, corner.y);
    for line in &lines {
        marks::tag(painter, backdrop, at, Align2::LEFT_TOP, line, color);
        at.y += marks::tag_size(painter, line).y + 6.0;
    }
    let Some((_, [low, high])) = legend.quantity else {
        return;
    };
    let bar = Rect::from_min_size(Pos2::new(corner.x, at.y + 6.0), BAR_SIZE);
    let step = bar.height() / BAR_STEPS as f32;
    for index in 0..BAR_STEPS {
        let share = (index as f64 + 0.5) / BAR_STEPS as f64;
        let top = bar.bottom() - step * (index + 1) as f32;
        let piece = Rect::from_min_size(Pos2::new(bar.left(), top), Vec2::new(bar.width(), step));
        painter.rect_filled(piece, 0.0, ramp(share));
    }
    let named = [
        (bar.right_top(), high),
        (bar.right_center(), (low + high) / 2.0),
        (bar.right_bottom(), low),
    ];
    for (place, value) in named {
        let text = marks::number(value);
        marks::tag(
            painter,
            backdrop,
            place + TAG_OFFSET,
            Align2::LEFT_CENTER,
            &text,
            color,
        );
    }
}
