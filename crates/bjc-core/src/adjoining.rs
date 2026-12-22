// BoltJointCheck - crates/bjc-core/src/adjoining.rs
// Adjoining structure of a body: a solid or hollow prism on its outer face.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! An adjoining structure continues a body away from the interfaces: below
//! the first body or above the last one. Its outline has the kind of its
//! body: a rectangle on a rectangular body, a circle on a disc or a ring.
//! With a wall it is hollow: a rectangular tube or a round tube. It is of
//! the material of its body and forms one solid with it; it acts in the
//! finite element model only.

use serde::{Deserialize, Serialize};

use crate::geometry::stack_layers;
use crate::model::{Body, Joint, ShapeKind};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adjoining {
    /// Extent in x of a rectangle; outer diameter on a disc or a ring.
    pub size_a: f64,
    /// Extent in z of a rectangle; unused on a disc or a ring.
    #[serde(default)]
    pub size_b: f64,
    /// Centre of the outline.
    pub x: f64,
    pub z: f64,
    /// Height away from the outer face of the body.
    pub height: f64,
    /// Wall thickness of a hollow structure; none for a solid one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wall: Option<f64>,
}

/// Side of the body that carries the structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Below the first body.
    Below,
    /// Above the last body.
    Above,
}

/// Side of the body `index` in a stack of `count` bodies that can carry a
/// structure; none for a body between two others.
pub fn side(index: usize, count: usize) -> Option<Side> {
    if index == 0 {
        Some(Side::Below)
    } else if index + 1 == count {
        Some(Side::Above)
    } else {
        None
    }
}

/// Outline in the plan: a rectangle with its half extents or a circle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outline {
    Rectangle { center: [f64; 2], half: [f64; 2] },
    Circle { center: [f64; 2], radius: f64 },
}

impl Outline {
    pub fn area(&self) -> f64 {
        match *self {
            Outline::Rectangle { half, .. } => 4.0 * half[0] * half[1],
            Outline::Circle { radius, .. } => std::f64::consts::PI * radius * radius,
        }
    }

    /// Distance of the point from the outline where it lies outside, zero
    /// inside.
    pub fn distance(&self, point: [f64; 2]) -> f64 {
        match *self {
            Outline::Rectangle { center, half } => {
                let dx = ((point[0] - center[0]).abs() - half[0]).max(0.0);
                let dz = ((point[1] - center[1]).abs() - half[1]).max(0.0);
                dx.hypot(dz)
            }
            Outline::Circle { center, radius } => {
                ((point[0] - center[0]).hypot(point[1] - center[1]) - radius).max(0.0)
            }
        }
    }

    /// Distance of the point from the edge where it lies inside, zero outside.
    pub fn depth(&self, point: [f64; 2]) -> f64 {
        match *self {
            Outline::Rectangle { center, half } => {
                let dx = half[0] - (point[0] - center[0]).abs();
                let dz = half[1] - (point[1] - center[1]).abs();
                dx.min(dz).max(0.0)
            }
            Outline::Circle { center, radius } => {
                (radius - (point[0] - center[0]).hypot(point[1] - center[1])).max(0.0)
            }
        }
    }
}

impl Adjoining {
    /// Outer outline on a body of the kind `shape`.
    pub fn outer(&self, shape: ShapeKind) -> Outline {
        let center = [self.x, self.z];
        match shape {
            ShapeKind::Rectangle => Outline::Rectangle {
                center,
                half: [self.size_a / 2.0, self.size_b / 2.0],
            },
            ShapeKind::Disc | ShapeKind::Ring => Outline::Circle {
                center,
                radius: self.size_a / 2.0,
            },
        }
    }

    /// Inner outline of a hollow structure.
    pub fn inner(&self, shape: ShapeKind) -> Option<Outline> {
        let wall = self.wall?;
        Some(match self.outer(shape) {
            Outline::Rectangle { center, half } => Outline::Rectangle {
                center,
                half: [half[0] - wall, half[1] - wall],
            },
            Outline::Circle { center, radius } => Outline::Circle {
                center,
                radius: radius - wall,
            },
        })
    }

    /// Largest wall the outline allows: half its smaller extent.
    pub fn widest_wall(&self, shape: ShapeKind) -> f64 {
        match shape {
            ShapeKind::Rectangle => self.size_a.min(self.size_b) / 2.0,
            ShapeKind::Disc | ShapeKind::Ring => self.size_a / 2.0,
        }
    }

    /// Area of the cross-section.
    pub fn area(&self, shape: ShapeKind) -> f64 {
        let inner = self.inner(shape).map_or(0.0, |inner| inner.area());
        self.outer(shape).area() - inner
    }

    /// Length by which the circle reaches into the material of the
    /// structure; zero when it lies outside or within the opening.
    pub fn overlap(&self, shape: ShapeKind, center: [f64; 2], radius: f64) -> f64 {
        let outside = self.outer(shape).distance(center);
        let within = self.inner(shape).map_or(0.0, |inner| inner.depth(center));
        (radius - outside.max(within)).max(0.0)
    }

    /// Length by which the outline passes the outline of the body or covers
    /// its bore; zero when the structure stands on the body.
    pub fn overhang(&self, body: &Body) -> f64 {
        let [dx, dz] = [self.x - body.x, self.z - body.z];
        let passing = match self.outer(body.shape) {
            Outline::Rectangle { half, .. } => {
                (dx.abs() + half[0] - body.size_a / 2.0).max(dz.abs() + half[1] - body.size_b / 2.0)
            }
            Outline::Circle { radius, .. } => dx.hypot(dz) + radius - body.size_a / 2.0,
        };
        let bore = match body.shape {
            ShapeKind::Ring => self.overlap(body.shape, [body.x, body.z], body.size_b / 2.0),
            _ => 0.0,
        };
        passing.max(bore).max(0.0)
    }
}

/// Lower and upper y of the structure of the body `index`; none without a
/// structure or on a body between two others.
pub fn span(joint: &Joint, index: usize) -> Option<[f64; 2]> {
    let structure = joint.bodies.get(index)?.adjoining?;
    let layers = stack_layers(joint);
    let [bottom, top] = layers[index];
    match side(index, joint.bodies.len())? {
        Side::Below => Some([bottom - structure.height, bottom]),
        Side::Above => Some([top, top + structure.height]),
    }
}
