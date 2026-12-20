// BoltJointCheck - crates/bjc-app/src/ui/mesh_paint.rs
// The surface of the finite element mesh in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The triangles that face the eye are painted from the back to the front,
//! each with its edges, so a nearer triangle covers what lies behind it.
//! All of them go into one mesh of the painter. Bolts held as beams join
//! them with the solids of the model view (see `mesh_rods`). A magnified
//! deformation moves every point by its displacement times a round factor
//! that makes the largest displacement a twentieth of the size of the
//! model. The pressure and the state of the interfaces show the faces of
//! the interface pairs alone. Hidden bolts take their nuts, washers and
//! beams with them.

use bjc_fem::surface::{Contact, Part, Surface};
use eframe::egui::{Color32, Mesh, Painter, Pos2, Shape, Vec2, Visuals};

use super::camera::Projection;
use super::canvas::body_tint;
use super::mesh_colors::{interfaces_only, point_colors, shows};
use super::mesh_legend::{legend, Legend};
use super::mesh_rods;
use super::mesh_view::MeshShown;
use super::scene::Scene;

const SHADE: f32 = 0.45;
const EDGE_WIDTH: f32 = 0.7;
const EDGE: Color32 = Color32::from_rgba_premultiplied(20, 24, 30, 150);
const WASHER: [u8; 3] = [214, 196, 150];
const BOLT: [u8; 3] = [176, 184, 196];
/// Largest displacement over the size of the model in a magnified view.
const DEFORMED_SHARE: f64 = 0.05;

/// A triangle to paint.
pub struct Drawn {
    pub corners: [[f64; 3]; 3],
    pub colors: [Color32; 3],
    pub facing: [f64; 3],
    /// The edges of the triangle are edges of elements.
    pub edged: bool,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn normal(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let (u, v) = (sub(b, a), sub(c, a));
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-30);
    n.map(|value| value / length)
}

fn length(vector: [f32; 3]) -> f64 {
    vector
        .iter()
        .map(|value| f64::from(*value).powi(2))
        .sum::<f64>()
        .sqrt()
}

/// A factor of 1, 2 or 5 times a power of ten that brings `largest` near
/// `wanted`.
fn round_factor(largest: f64, wanted: f64) -> f64 {
    if largest <= 0.0 {
        return 1.0;
    }
    let raw = wanted / largest;
    let power = 10f64.powf(raw.log10().floor());
    [5.0, 2.0, 1.0]
        .into_iter()
        .map(|step| step * power)
        .find(|factor| *factor <= raw)
        .unwrap_or(power)
}

fn part_color(part: Part) -> Color32 {
    let [red, green, blue] = match part {
        Part::Body(index) => {
            let [red, green, blue, _] = body_tint(index);
            [red, green, blue]
        }
        Part::Washer => WASHER,
        Part::Bolt(_) => BOLT,
    };
    Color32::from_rgb(red, green, blue)
}

/// The colour under the share `light` of light.
pub fn dim(color: Color32, light: f32) -> Color32 {
    let share = SHADE + (1.0 - SHADE) * light;
    let channel = |value: u8| (f32::from(value) * share) as u8;
    Color32::from_rgb(channel(color.r()), channel(color.g()), channel(color.b()))
}

fn edge(mesh: &mut Mesh, from: Pos2, to: Pos2) {
    let along = to - from;
    if along.length() < 0.5 {
        return;
    }
    let across = Vec2::new(-along.y, along.x).normalized() * (EDGE_WIDTH / 2.0);
    let start = mesh.vertices.len() as u32;
    for point in [from - across, from + across, to + across, to - across] {
        mesh.colored_vertex(point, EDGE);
    }
    mesh.add_triangle(start, start + 1, start + 2);
    mesh.add_triangle(start, start + 2, start + 3);
}

/// The triangles of the surface and of the bolts held as beams, with the
/// colours of the points or else those of the parts.
pub fn triangles(
    (surface, shown, bolts): (&Surface, MeshShown, bool),
    colors: Option<&[Color32]>,
    scene: &Scene,
    factor: f64,
) -> Vec<Drawn> {
    let step = shown.results();
    let places: Vec<[f64; 3]> = surface
        .points
        .iter()
        .zip(&shown.moves(surface))
        .map(|(point, shift)| {
            [0, 1, 2].map(|axis| f64::from(point[axis]) + factor * f64::from(shift[axis]))
        })
        .collect();
    let only = interfaces_only(shown.coloring);
    let outside = |point: &u32| surface.contacts[step][*point as usize] == Contact::None;
    let mut found = Vec::new();
    for (index, triangle) in surface.triangles.iter().enumerate() {
        if (only && triangle.iter().any(outside)) || !shows(surface.parts[index], bolts) {
            continue;
        }
        let corners = triangle.map(|point| places[point as usize]);
        let colors = match colors {
            Some(colors) => triangle.map(|point| colors[point as usize]),
            None => [part_color(surface.parts[index]); 3],
        };
        let [a, b, c] = corners;
        let facing = normal(a, b, c);
        let edged = true;
        found.push(Drawn {
            corners,
            colors,
            facing,
            edged,
        });
    }
    if !only && bolts {
        for facet in mesh_rods::facets(scene, &surface.rods, shown, factor) {
            let [red, green, blue] = facet.tint;
            found.push(Drawn {
                corners: facet.corners,
                colors: [Color32::from_rgb(red, green, blue); 3],
                facing: facet.normal,
                edged: false,
            });
        }
    }
    found
}

/// Paints the surface of the mesh in place of the solids of `scene`.
pub fn paint(
    painter: &Painter,
    visuals: &Visuals,
    projection: &Projection,
    (surface, shown, bolts): (&Surface, MeshShown, bool),
    scene: &Scene,
) {
    let largest = shown
        .moves(surface)
        .iter()
        .map(|m| length(*m))
        .fold(0.0, f64::max);
    let factor = if shown.deformed {
        round_factor(largest, DEFORMED_SHARE * 2.0 * scene.radius)
    } else {
        0.0
    };
    let (colors, scale) = point_colors(surface, shown, bolts);
    let mut drawn = triangles((surface, shown, bolts), colors.as_deref(), scene, factor);
    drawn.retain(|item| projection.faces_eye(item.facing));
    let depth = |item: &Drawn| {
        item.corners
            .iter()
            .map(|c| projection.depth(*c))
            .sum::<f64>()
    };
    drawn.sort_by(|left, right| depth(left).total_cmp(&depth(right)));
    let mut mesh = Mesh::default();
    for item in &drawn {
        let light = projection.light(item.facing);
        let screen = item.corners.map(|corner| projection.point(corner));
        let start = mesh.vertices.len() as u32;
        for (corner, color) in screen.iter().zip(item.colors) {
            mesh.colored_vertex(*corner, dim(color, light));
        }
        mesh.add_triangle(start, start + 1, start + 2);
        if item.edged {
            for side in 0..3 {
                edge(&mut mesh, screen[side], screen[(side + 1) % 3]);
            }
        }
    }
    painter.add(Shape::mesh(mesh));
    legend(
        painter,
        visuals,
        &Legend {
            coloring: shown.coloring,
            scale,
            step: shown.step,
            factor,
        },
    );
}
