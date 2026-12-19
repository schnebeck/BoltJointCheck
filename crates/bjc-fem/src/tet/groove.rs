// BoltJointCheck - crates/bjc-fem/src/tet/groove.rs
// Ring grooves of the free mesher: the two wall circles and the depth of each groove.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A groove in the upper face of a body leaves the annulus between its two
//! circles out of the top sheet of the body and adds a floor sheet over the
//! annulus at its depth. The circles carry no frame polygon, so the level
//! places their points by the size field; the walls between the top sheet
//! and the floor follow the circles as cylinders. The body above keeps the
//! annulus in its bottom sheet and finds no partner nodes there, so the
//! groove is an open gap without contact.

use bjc_core::model::Joint;

use crate::outline::{distance, Point};
use crate::tet::curves::Curve;

#[derive(Debug, Clone, PartialEq)]
pub struct GrooveCurves {
    pub inner: Curve,
    pub outer: Curve,
    pub depth: f64,
}

impl GrooveCurves {
    /// Whether the plan point lies in the opening of the groove.
    pub fn contains(&self, point: Point) -> bool {
        self.outer.contains(point) && !self.inner.contains(point)
    }

    pub fn curves(&self) -> [&Curve; 2] {
        [&self.inner, &self.outer]
    }
}

fn circle(center: Point, radius: f64) -> Curve {
    Curve::Circle {
        center,
        radius,
        polygon: Vec::new(),
    }
}

/// The groove curves of every body, by the index of the body.
pub fn grooves(joint: &Joint) -> Vec<Option<GrooveCurves>> {
    let of = |body: &bjc_core::model::Body| {
        let groove = body.groove?;
        let center = [body.x, body.z];
        Some(GrooveCurves {
            inner: circle(center, groove.inner()),
            outer: circle(center, groove.outer()),
            depth: groove.depth,
        })
    };
    joint.bodies.iter().map(of).collect()
}

/// Distance of the plan point from the annulus of the groove; zero inside.
pub fn apart(center: Point, radii: [f64; 2], point: Point) -> f64 {
    let from = distance(center, point);
    (radii[0] - from).max(from - radii[1]).max(0.0)
}
