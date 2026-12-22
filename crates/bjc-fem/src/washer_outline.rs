// BoltJointCheck - crates/bjc-fem/src/washer_outline.rs
// Section of a washer as a solid of revolution.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The washer has rings of nodes at its hole and its rim, at the bearing
//! diameter of head or nut and at the chamfer of the hole, so the faces
//! that bear end on edges of its mesh.

use bjc_core::fittings::Washer;
use bjc_core::model::Joint;

use crate::solid_shape::{divisions, Shape};

/// Layers of a washer through its thickness.
const LAYERS: usize = 2;
/// Least width of a ring of the washer, as share of its whole width.
const THIN: f64 = 0.02;

/// The outline of a washer between the heights `low` and `high`; `bearing`
/// is the radius of the ring that head or nut bear on, `chamfer` that of
/// the chamfer at the hole or zero.
pub(crate) fn outline(
    joint: &Joint,
    washer: &Washer,
    axis: [f64; 2],
    [low, high]: [f64; 2],
    [bearing, chamfer]: [f64; 2],
) -> Shape {
    let mut radii = vec![washer.inner / 2.0, washer.outer / 2.0];
    for radius in [bearing, chamfer] {
        let least = THIN * (radii[radii.len() - 1] - radii[0]);
        if radii.iter().all(|known| (known - radius).abs() > least) && radius > radii[0] {
            let place = radii.iter().filter(|known| **known < radius).count();
            if place < radii.len() {
                radii.insert(place, radius);
            }
        }
    }
    let levels: Vec<f64> = (0..=LAYERS)
        .map(|index| low + (high - low) * index as f64 / LAYERS as f64)
        .collect();
    let count = divisions(&joint.fem.solid, joint.fem.mesh).max(16);
    Shape {
        axis,
        turn: 0.0,
        reach: vec![radii.len(); LAYERS],
        start: 1,
        divisions: count + count % 2,
        cut: 0,
        low: 0,
        high: 0,
        base: 0,
        head: LAYERS,
        hole: washer.inner / 2.0,
        thread: washer.inner / 2.0,
        engaged: None,
        nut: None,
        cone: None,
        radii,
        levels,
    }
}
