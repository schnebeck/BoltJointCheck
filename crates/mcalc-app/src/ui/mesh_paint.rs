// MCalc - crates/mcalc-app/src/ui/mesh_paint.rs
// The surface of the finite element mesh in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The triangles that face the eye are painted from the back to the front,
//! each with its edges, so a nearer triangle covers what lies behind it.
//! All of them go into one mesh of the painter. A magnified deformation
//! moves every point by its displacement times a round factor that makes
//! the largest displacement a twentieth of the size of the model.

use eframe::egui::{Color32, Mesh, Painter, Pos2, Shape, Vec2, Visuals};
use mcalc_fem::surface::{Part, Surface};

use super::bolt_marks::ramp;
use super::camera::Projection;
use super::canvas::body_tint;
use super::mesh_legend::{legend, Legend};
use super::mesh_view::{Coloring, MeshShown};

const SHADE: f32 = 0.45;
const EDGE_WIDTH: f32 = 0.7;
const EDGE: Color32 = Color32::from_rgba_premultiplied(20, 24, 30, 150);
const WASHER: [u8; 3] = [214, 196, 150];
const BOLT: [u8; 3] = [176, 184, 196];
/// Largest displacement over the size of the model in a magnified view.
const DEFORMED_SHARE: f64 = 0.05;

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

fn part_color(part: Part) -> [u8; 3] {
    match part {
        Part::Body(index) => {
            let [red, green, blue, _] = body_tint(index);
            [red, green, blue]
        }
        Part::Washer => WASHER,
        Part::Bolt(_) => BOLT,
    }
}

fn dim(color: Color32, light: f32) -> Color32 {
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

/// Value of every point for the colouring, with its range; none for the
/// colouring by part.
fn values(surface: &Surface, shown: MeshShown) -> Option<(Vec<f64>, [f64; 2])> {
    let step = shown.step.min(1);
    let values: Vec<f64> = match shown.coloring {
        Coloring::Parts => return None,
        Coloring::Displacement => surface.moves[step].iter().map(|m| length(*m)).collect(),
        Coloring::Stress => surface.stresses[step]
            .iter()
            .map(|s| f64::from(*s))
            .collect(),
    };
    let high = values.iter().copied().fold(0.0, f64::max);
    Some((values, [0.0, high]))
}

/// Paints the surface; `size` is the size of the model.
pub fn paint(
    painter: &Painter,
    visuals: &Visuals,
    projection: &Projection,
    (surface, shown): (&Surface, MeshShown),
    size: f64,
) {
    let step = shown.step.min(1);
    let largest = surface.moves[step]
        .iter()
        .map(|m| length(*m))
        .fold(0.0, f64::max);
    let factor = if shown.deformed {
        round_factor(largest, DEFORMED_SHARE * size)
    } else {
        0.0
    };
    let places: Vec<[f64; 3]> = surface
        .points
        .iter()
        .zip(&surface.moves[step])
        .map(|(point, shift)| {
            [0, 1, 2].map(|axis| f64::from(point[axis]) + factor * f64::from(shift[axis]))
        })
        .collect();
    let colored = values(surface, shown);
    let mut order: Vec<(f64, usize, [f64; 3])> = Vec::new();
    for (index, triangle) in surface.triangles.iter().enumerate() {
        let [a, b, c] = triangle.map(|point| places[point as usize]);
        let facing = normal(a, b, c);
        if projection.faces_eye(facing) {
            let depth = (projection.depth(a) + projection.depth(b) + projection.depth(c)) / 3.0;
            order.push((depth, index, facing));
        }
    }
    order.sort_by(|left, right| left.0.total_cmp(&right.0));
    let mut mesh = Mesh::default();
    for (_, index, facing) in order {
        let triangle = surface.triangles[index];
        let light = projection.light(facing);
        let screen = triangle.map(|point| projection.point(places[point as usize]));
        let start = mesh.vertices.len() as u32;
        for (corner, point) in screen.iter().zip(triangle) {
            let color = match &colored {
                Some((values, [low, high])) => {
                    let share = (values[point as usize] - low) / (high - low).max(1e-30);
                    ramp(share)
                }
                None => {
                    let [red, green, blue] = part_color(surface.parts[index]);
                    Color32::from_rgb(red, green, blue)
                }
            };
            mesh.colored_vertex(*corner, dim(color, light));
        }
        mesh.add_triangle(start, start + 1, start + 2);
        for side in 0..3 {
            edge(&mut mesh, screen[side], screen[(side + 1) % 3]);
        }
    }
    painter.add(Shape::mesh(mesh));
    let quantity = colored.map(|(_, span)| (shown.coloring, span));
    legend(
        painter,
        visuals,
        &Legend {
            quantity,
            step,
            factor,
        },
    );
}
