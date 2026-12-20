// BoltJointCheck - crates/bjc-app/src/report/pictures.rs
// Pictures of the finite element result for the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Two pictures stand side by side: the equivalent stress on the joint in
//! the oblique view and the pressure in the interface in the top view of
//! the sketch, both under the working loads. Colours and scales are those
//! of the mesh view in the window.

use bjc_core::model::Joint;
use bjc_fem::surface::Surface;
use eframe::egui::{Pos2, Rect, Vec2};

use super::raster::{render, Raster};
use crate::i18n::{fill, tr};
use crate::texts::format_number;
use crate::ui::bolt_marks::ramp;
use crate::ui::camera::{Camera, Preset};
use crate::ui::mesh_colors::{point_colors, Scale};
use crate::ui::mesh_legend::{decimals, unit_key};
use crate::ui::mesh_paint::triangles;
use crate::ui::mesh_view::{Coloring, MeshShown};
use crate::ui::scene;

/// Most pixels of a picture across and down.
const PIXELS: [usize; 2] = [760, 640];
/// Side of the surface the view is laid out on before it is cut.
const SIDE: f32 = 1000.0;
/// Colours of the bar below a picture.
const BAR_STEPS: usize = 64;
/// Index of the step under the working loads.
const LOAD: usize = 1;

/// A picture with its colour bar.
pub struct Picture {
    pub caption: String,
    pub image: Raster,
    pub bar: Raster,
    /// What the left and the right end of the bar stand for.
    pub ends: [String; 2],
    /// The largest value, where the scale ends below it.
    pub note: String,
}

fn bar() -> Raster {
    let colors = (0..BAR_STEPS).map(|step| ramp((step as f64 + 0.5) / BAR_STEPS as f64));
    Raster {
        width: BAR_STEPS,
        height: 1,
        bytes: colors
            .flat_map(|color| [color.r(), color.g(), color.b()])
            .collect(),
    }
}

fn picture(
    joint: &Joint,
    surface: &Surface,
    coloring: Coloring,
    preset: Preset,
) -> Option<Picture> {
    let scene = scene::build(joint)?;
    let shown = MeshShown {
        on: true,
        coloring,
        step: LOAD,
        ..MeshShown::default()
    };
    let what = (surface, shown, true);
    let (colors, scale) = point_colors(surface, shown, true);
    let Scale::Ramp { span, largest, .. } = scale else {
        return None;
    };
    let room = Rect::from_min_size(Pos2::ZERO, Vec2::splat(SIDE));
    let projection = Camera::preset(preset).projection(scene.center, scene.radius, room);
    let drawn = triangles(what, colors.as_deref(), &scene, 0.0);
    let image = render(&drawn, &projection, PIXELS)?;
    let places = decimals(span[1]);
    let top = format_number(span[1], places);
    let most = format_number(largest, places);
    let clipped = top != most;
    Some(Picture {
        caption: tr(unit_key(coloring)?).to_string(),
        image,
        bar: bar(),
        ends: [
            format_number(span[0], places),
            if clipped {
                format!("\u{2265} {top}")
            } else {
                top
            },
        ],
        note: if clipped {
            fill("report.picture_largest", &[&most])
        } else {
            String::new()
        },
    })
}

/// The pictures of a result; none for a result without a surface.
pub fn pictures(joint: &Joint, surface: &Surface) -> Vec<Picture> {
    if surface.triangles.is_empty() {
        return Vec::new();
    }
    let wanted = [
        (Coloring::Stress, Preset::Oblique),
        (Coloring::Pressure, Preset::Top),
    ];
    let found = wanted.into_iter();
    found
        .filter_map(|(coloring, preset)| picture(joint, surface, coloring, preset))
        .collect()
}
