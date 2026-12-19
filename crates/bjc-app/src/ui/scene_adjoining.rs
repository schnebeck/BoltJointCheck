// BoltJointCheck - crates/bjc-app/src/ui/scene_adjoining.rs
// Solids of the adjoining structures for the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A structure is drawn like a body of its outline between the heights it
//! spans: a cylinder or tube on a round body, a box or a rectangular frame
//! on a rectangle.

use bjc_core::adjoining::{span, Outline};
use bjc_core::model::Joint;

use super::solid::{cuboid, pillar, tube, Patch, Pillar, Solid, Tint};

const ROUND_SIDES: usize = 40;
const UPWARDS: [f64; 3] = [0.0, 1.0, 0.0];
const DOWNWARDS: [f64; 3] = [0.0, -1.0, 0.0];

/// Corners of a rectangle at height `y`, counter-clockwise seen from above.
fn corners(center: [f64; 2], half: [f64; 2], y: f64) -> [[f64; 3]; 4] {
    let [x, z] = center;
    [
        [x - half[0], y, z - half[1]],
        [x + half[0], y, z - half[1]],
        [x + half[0], y, z + half[1]],
        [x - half[0], y, z + half[1]],
    ]
}

/// Outward normals of the four sides that start at the corners of `corners`.
const SIDE_NORMALS: [[f64; 3]; 4] = [
    [0.0, 0.0, -1.0],
    [1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0],
    [-1.0, 0.0, 0.0],
];

/// Rectangular frame: outer and inner walls and the two end faces, each
/// end laid out as one strip per side.
fn frame(center: [f64; 2], outer: [f64; 2], inner: [f64; 2], y: [f64; 2], fill: Tint) -> Solid {
    let mut patches = Vec::new();
    let low = [corners(center, outer, y[0]), corners(center, inner, y[0])];
    let high = [corners(center, outer, y[1]), corners(center, inner, y[1])];
    for side in 0..4 {
        let next = (side + 1) % 4;
        for (loop_index, sign) in [(0, 1.0), (1, -1.0)] {
            let normal = SIDE_NORMALS[side].map(|value| value * sign);
            let points = vec![
                low[loop_index][side],
                low[loop_index][next],
                high[loop_index][next],
                high[loop_index][side],
            ];
            let outlined = true;
            patches.push(Patch {
                points,
                normal,
                fill: Some(fill),
                outlined,
            });
        }
        for (ring, normal) in [(&low, DOWNWARDS), (&high, UPWARDS)] {
            let points = vec![ring[0][side], ring[0][next], ring[1][next], ring[1][side]];
            patches.push(Patch {
                points,
                normal,
                fill: Some(fill),
                outlined: false,
            });
        }
    }
    let center = [center[0], (y[0] + y[1]) / 2.0, center[1]];
    Solid { patches, center }
}

/// The solid of the structure of the body `index`; none without one.
pub fn solid(joint: &Joint, index: usize, fill: Tint) -> Option<Solid> {
    let body = &joint.bodies[index];
    let part = body.adjoining?;
    let y = span(joint, index)?;
    let inner = part.inner(body.shape);
    Some(match (part.outer(body.shape), inner) {
        (Outline::Rectangle { center, half }, Some(Outline::Rectangle { half: open, .. })) => {
            frame(center, half, open, y, fill)
        }
        (Outline::Rectangle { center, half }, _) => cuboid(
            [center[0] - half[0], y[0], center[1] - half[1]],
            [center[0] + half[0], y[1], center[1] + half[1]],
            fill,
        ),
        (Outline::Circle { center, radius }, inner) => {
            let round = Pillar {
                x: center[0],
                z: center[1],
                radius,
                low: y[0],
                high: y[1],
                sides: ROUND_SIDES,
            };
            match inner {
                Some(Outline::Circle { radius: bore, .. }) => tube(round, bore, fill),
                _ => pillar(round, fill),
            }
        }
    })
}
