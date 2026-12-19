// BoltJointCheck - crates/bjc-core/src/geometry.rs
// Outline geometry of the clamped bodies in the interface plane (x and z).
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::model::{Body, Joint, ShapeKind};

/// Axis-aligned rectangle given by its corner coordinates as x and z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: [f64; 2],
    pub max: [f64; 2],
}

impl Bounds {
    fn around(x: f64, z: f64, half_x: f64, half_z: f64) -> Bounds {
        Bounds {
            min: [x - half_x, z - half_z],
            max: [x + half_x, z + half_z],
        }
    }

    fn union(self, other: Bounds) -> Bounds {
        Bounds {
            min: [self.min[0].min(other.min[0]), self.min[1].min(other.min[1])],
            max: [self.max[0].max(other.max[0]), self.max[1].max(other.max[1])],
        }
    }

    /// Extent along the first coordinate.
    pub fn width(&self) -> f64 {
        self.max[0] - self.min[0]
    }

    /// Extent along the second coordinate.
    pub fn height(&self) -> f64 {
        self.max[1] - self.min[1]
    }
}

/// Half extents of the body outline in x and z.
pub fn half_extent(body: &Body) -> [f64; 2] {
    match body.shape {
        ShapeKind::Rectangle => [body.size_a / 2.0, body.size_b / 2.0],
        ShapeKind::Disc | ShapeKind::Ring => [body.size_a / 2.0, body.size_a / 2.0],
    }
}

pub fn body_bounds(body: &Body) -> Bounds {
    let [half_x, half_z] = half_extent(body);
    Bounds::around(body.x, body.z, half_x, half_z)
}

/// Smallest value of `direction` . p over the outline of the body; for a
/// unit vector `direction` the position of the edge of the body on the
/// side against `direction`.
pub fn lowest_along(body: &Body, direction: [f64; 2]) -> f64 {
    let [half_x, half_z] = half_extent(body);
    let centre = direction[0] * body.x + direction[1] * body.z;
    let reach = match body.shape {
        ShapeKind::Rectangle => half_x * direction[0].abs() + half_z * direction[1].abs(),
        ShapeKind::Disc | ShapeKind::Ring => half_x * direction[0].hypot(direction[1]),
    };
    centre - reach
}

/// Distance from the point to the nearest edge of the body material.
/// Positive inside the material, negative outside.
pub fn edge_distance(body: &Body, x: f64, z: f64) -> f64 {
    let dx = x - body.x;
    let dz = z - body.z;
    let radius = dx.hypot(dz);
    match body.shape {
        ShapeKind::Rectangle => {
            let [half_x, half_z] = half_extent(body);
            (half_x - dx.abs()).min(half_z - dz.abs())
        }
        ShapeKind::Disc => body.size_a / 2.0 - radius,
        ShapeKind::Ring => (body.size_a / 2.0 - radius).min(radius - body.size_b / 2.0),
    }
}

/// Bounds of everything that is drawn or checked: bodies, bolts and load points.
pub fn joint_bounds(joint: &Joint) -> Option<Bounds> {
    let bodies = joint.bodies.iter().map(body_bounds);
    let bolts = joint.bolts();
    let bolts = bolts
        .iter()
        .map(|bolt| Bounds::around(bolt.x, bolt.z, bolt.diameter, bolt.diameter));
    let loads = joint
        .loads
        .iter()
        .map(|load| Bounds::around(load.point[0], load.point[2], 0.0, 0.0));
    bodies.chain(bolts).chain(loads).reduce(Bounds::union)
}

/// Lower and upper y of every body. The first body ends at the interface
/// plane y = 0, the others are stacked above it.
pub fn stack_layers(joint: &Joint) -> Vec<[f64; 2]> {
    let mut top = 0.0;
    joint
        .bodies
        .iter()
        .enumerate()
        .map(|(index, body)| {
            if index == 0 {
                return [-body.thickness, 0.0];
            }
            let bottom = top;
            top += body.thickness;
            [bottom, top]
        })
        .collect()
}
