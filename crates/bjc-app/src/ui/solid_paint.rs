// BoltJointCheck - crates/bjc-app/src/ui/solid_paint.rs
// Paints the solids of the 3D view in an order that needs no depth buffer.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Painting order replaces a depth buffer. A solid is painted as a unit: the
//! faces turned away from the eye first, then the faces turned to it. Within
//! each of the two groups the faces of a solid do not cover one another, so
//! their order is free and cannot change while the model turns. The solids
//! follow one another from the farthest to the nearest; solids at the same
//! distance keep the order of the model.
//!
//! The translucent bodies come first. The opaque bolts follow and show only
//! the faces turned to the eye, so every bolt stays visible through the
//! bodies.

use eframe::egui::{Color32, Mesh, Painter, Pos2, Shape, Stroke, Visuals};

use super::camera::Projection;
use super::canvas;
use super::solid::{Patch, Solid};

/// Share of the full brightness that a face keeps without light.
const SHADE: f32 = 0.5;
/// Distances to the eye closer than this many millimetres count as equal.
const DEPTH_STEP: f64 = 1e-3;

/// Draws every edge as a line of its own. A closed outline joins its edges
/// at the corners, and the join of a face seen almost edge-on reaches far
/// beyond the face.
fn edges(painter: &Painter, points: &[Pos2], stroke: Stroke) {
    let next = points.iter().cycle().skip(1);
    for (from, to) in points.iter().zip(next) {
        painter.line_segment([*from, *to], stroke);
    }
}

/// Fills the convex outline with a fan of plain triangles. The rim is left
/// unsmoothed: smoothing pulls the acute corners of a face seen at a flat
/// angle far outwards, and it leaves seams between faces that share an edge.
fn fan(points: &[Pos2], fill: Color32) -> Mesh {
    let mut mesh = Mesh::default();
    for point in points {
        mesh.colored_vertex(*point, fill);
    }
    for index in 2..points.len() as u32 {
        mesh.add_triangle(0, index - 1, index);
    }
    mesh
}

fn patch(painter: &Painter, visuals: &Visuals, projection: &Projection, patch: &Patch) {
    let points: Vec<Pos2> = patch
        .points
        .iter()
        .map(|point| projection.point(*point))
        .collect();
    if let Some([red, green, blue, opacity]) = patch.fill {
        let light = projection.light(patch.normal);
        let dim = |channel: u8| (f32::from(channel) * (SHADE + (1.0 - SHADE) * light)) as u8;
        let fill = Color32::from_rgba_unmultiplied(dim(red), dim(green), dim(blue), opacity);
        painter.add(Shape::mesh(fan(&points, fill)));
    }
    if patch.outlined {
        edges(painter, &points, canvas::outline(visuals));
    }
}

/// Paints the solids from the farthest to the nearest. `see_through` also
/// shows the faces turned away from the eye, behind the others.
pub fn solids(
    painter: &Painter,
    visuals: &Visuals,
    projection: &Projection,
    solids: &[Solid],
    see_through: bool,
) {
    let rank = |solid: &Solid| (projection.depth(solid.center) / DEPTH_STEP).round();
    let mut order: Vec<(f64, &Solid)> = solids.iter().map(|solid| (rank(solid), solid)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, solid) in order {
        let (near, far): (Vec<&Patch>, Vec<&Patch>) = solid
            .patches
            .iter()
            .partition(|item| projection.faces_eye(item.normal));
        let hidden = if see_through { far } else { Vec::new() };
        for item in hidden.into_iter().chain(near) {
            patch(painter, visuals, projection, item);
        }
    }
}
