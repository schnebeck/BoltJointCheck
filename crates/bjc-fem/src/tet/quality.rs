// BoltJointCheck - crates/bjc-fem/src/tet/quality.rs
// Measures of the surface mesh: closure, orientation, volume and shape.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::tet::shell::{Face, Part, Shell};
use crate::tet::surface::Surface;

pub(crate) fn corners(surface: &Surface, triangle: [usize; 3]) -> [[f64; 3]; 3] {
    triangle.map(|point| surface.points[point])
}

pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn length(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// Whether every edge of the shell is used once in each direction: the
/// shell is closed and consistently oriented.
pub fn closed(shell: &Shell) -> bool {
    tet_mesher::closed(&shell.mesher(0))
}

/// Enclosed volume; positive for outward normals.
pub fn volume(surface: &Surface, shell: &Shell) -> f64 {
    tet_mesher::enclosed_volume(&surface.points, &shell.mesher(0))
}

/// Smallest angle of all shell triangles, in degrees.
pub fn smallest_angle(surface: &Surface) -> f64 {
    let mut smallest = 180.0_f64;
    for shell in &surface.shells {
        for triangle in &shell.triangles {
            let points = corners(surface, *triangle);
            for at in 0..3 {
                let (one, two) = (
                    sub(points[(at + 1) % 3], points[at]),
                    sub(points[(at + 2) % 3], points[at]),
                );
                let angle = length(cross(one, two)).atan2(dot(one, two)).to_degrees();
                smallest = smallest.min(angle);
            }
        }
    }
    smallest
}

/// Longest edge over the field size at the centre, for every triangle.
pub fn size_ratios(surface: &Surface) -> Vec<f64> {
    let mut ratios = Vec::new();
    for shell in &surface.shells {
        for triangle in &shell.triangles {
            let points = corners(surface, *triangle);
            let longest = (0..3)
                .map(|at| length(sub(points[at], points[(at + 1) % 3])))
                .fold(0.0, f64::max);
            let center =
                [0, 1, 2].map(|axis| points.iter().map(|point| point[axis]).sum::<f64>() / 3.0);
            ratios.push(longest / surface.field.size_at(center));
        }
    }
    ratios
}

/// Directed edges of the shell without their reverse partner.
pub fn open_edges(shell: &Shell) -> Vec<[usize; 2]> {
    tet_mesher::open_edges(&shell.mesher(0))
}

/// The triangle with the smallest angle: angle in degrees, part, face and
/// corners.
pub fn worst_triangle(surface: &Surface) -> (f64, Part, Face, [[f64; 3]; 3]) {
    let mut worst = (180.0, Part::Body(0), Face::Wall, [[0.0; 3]; 3]);
    for shell in &surface.shells {
        for (triangle, face) in shell.triangles.iter().zip(&shell.faces) {
            let points = corners(surface, *triangle);
            for at in 0..3 {
                let one = sub(points[(at + 1) % 3], points[at]);
                let two = sub(points[(at + 2) % 3], points[at]);
                let angle = length(cross(one, two)).atan2(dot(one, two)).to_degrees();
                if angle < worst.0 {
                    worst = (angle, shell.part, *face, points);
                }
            }
        }
    }
    worst
}
