// BoltJointCheck - crates/bjc-fem/src/tet/girth.rs
// Volume of a round wall: its flat triangles cut into the circle, between
// the rows of points by more than at them. The inner points of the wall
// move out from the axis until the wall encloses the volume of the true
// cylinder, as the polygons of a level enclose the area of their circle.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use crate::outline::Point;
use crate::tet::shell::Store;

/// Rounds of the secant search for the scale of the inner points.
const ROUNDS: usize = 6;
/// Largest relative difference between the meshed and the true volume
/// that the wall is corrected for; a larger one marks a wall that is no
/// full cylinder. A hole of eight sides cuts some six per cent.
const REACH: f64 = 0.15;
/// Relative accuracy of the volume.
const ACCURACY: f64 = 1e-9;

/// Flux of the plan field (x, 0, z) / 2 around the centre through the
/// triangles: the volume between the axis and the wall, signed by the
/// orientation of the triangles.
fn flux(points: &[[f64; 3]], triangles: &[[usize; 3]], center: Point) -> f64 {
    let mut sum = 0.0;
    for triangle in triangles {
        let [a, b, c] = triangle.map(|at| points[at]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let normal_x = u[1] * v[2] - u[2] * v[1];
        let normal_z = u[0] * v[1] - u[1] * v[0];
        let dx = (a[0] + b[0] + c[0]) / 3.0 - center[0];
        let dz = (a[2] + b[2] + c[2]) / 3.0 - center[1];
        sum += 0.25 * (dx * normal_x + dz * normal_z);
    }
    sum
}

/// Moves the points of the wall strictly between the heights radially so
/// that the wall triangles enclose the volume of the cylinder of the radius.
pub fn true_girth(
    store: &mut Store,
    triangles: &[[usize; 3]],
    center: Point,
    radius: f64,
    heights: [f64; 2],
) {
    let span = heights[1] - heights[0];
    let margin = 1e-9 * span.abs().max(1.0);
    let mut inner: Vec<usize> = triangles
        .iter()
        .flatten()
        .copied()
        .filter(|at| {
            let y = store.points[*at][1];
            y > heights[0] + margin && y < heights[1] - margin
        })
        .collect();
    inner.sort_unstable();
    inner.dedup();
    let start: Vec<[f64; 3]> = inner.iter().map(|at| store.points[*at]).collect();
    let found = flux(&store.points, triangles, center);
    let target = found.signum() * PI * radius * radius * span;
    if inner.is_empty() || (found - target).abs() > REACH * target.abs() {
        crate::trace::line(|| {
            let count = inner.len();
            format!("tet wall r {radius:.3} at {heights:?}: {count} inner points, volume {found:.1} of {target:.1} stays")
        });
        return;
    }
    let place = |scale: f64, points: &mut [[f64; 3]]| {
        for (at, origin) in inner.iter().zip(&start) {
            points[*at] = [
                center[0] + scale * (origin[0] - center[0]),
                origin[1],
                center[1] + scale * (origin[2] - center[1]),
            ];
        }
        flux(points, triangles, center) - target
    };
    let (mut low, mut high) = (1.0, 1.0 + (target - found) / (2.0 * target));
    let mut error_low = found - target;
    for _ in 0..ROUNDS {
        let error_high = place(high, &mut store.points);
        if error_high.abs() <= ACCURACY * target.abs() || error_high == error_low {
            return;
        }
        let next = high - error_high * (high - low) / (error_high - error_low);
        (low, error_low, high) = (high, error_high, next);
    }
    place(high, &mut store.points);
}
