// BoltJointCheck - crates/bjc-fem/src/frame_adjoining.rs
// Loops of the adjoining structure of a body in the plan.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The loops of a structure enter the common triangulation like the
//! outlines of the bodies, so its walls run along edges of the plan. Its
//! circles get the segment count of a body circle of the same radius: a
//! tube flush with a round body shares the polygon of the body outline.

use bjc_core::adjoining::{side, Outline, Side};
use bjc_core::model::Joint;

use crate::finding::Finding;
use crate::frame_room::{round_least, ROUND_SEGMENTS};
use crate::outline::{area, contains, rectangle, segments, Point, Ring};

/// Outer and inner loop of the structure of one body.
#[derive(Debug, Clone, PartialEq)]
pub struct AdjoiningLoops {
    pub outer: Vec<Point>,
    pub inner: Option<Vec<Point>>,
    /// Whether it stands below the first body; otherwise above the last.
    pub below: bool,
}

impl AdjoiningLoops {
    /// Whether the point lies in the material of the structure.
    pub fn contains(&self, point: Point) -> bool {
        let open = self
            .inner
            .as_ref()
            .is_some_and(|inner| contains(inner, point));
        contains(&self.outer, point) && !open
    }

    /// Area of the cross-section with the polygons of the mesh.
    pub fn area(&self) -> f64 {
        area(&self.outer).abs() - self.inner.as_ref().map_or(0.0, |inner| area(inner).abs())
    }
}

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn polygon(joint: &Joint, outline: Outline, size: f64) -> Result<Vec<Point>, ()> {
    match outline {
        Outline::Rectangle { center, half } if positive(half[0]) && positive(half[1]) => {
            Ok(rectangle(center, half))
        }
        Outline::Circle { center, radius } if positive(radius) => {
            let least = round_least(joint, center, radius, ROUND_SEGMENTS);
            Ok(Ring::new(center, radius, segments(radius, size, least)).points)
        }
        _ => Err(()),
    }
}

/// The loops of the structure of the body `index`; none without one. A
/// structure on a body between two others or with sizes that form no
/// outline ends with the finding of the body size.
pub fn adjoining_loops(
    joint: &Joint,
    index: usize,
    size: f64,
) -> Result<Option<AdjoiningLoops>, Finding> {
    let body = &joint.bodies[index];
    let Some(part) = body.adjoining else {
        return Ok(None);
    };
    let wrong = Finding::BodySize { body: index };
    let place = side(index, joint.bodies.len()).ok_or(wrong.clone())?;
    if !positive(part.height) {
        return Err(wrong);
    }
    let outer = polygon(joint, part.outer(body.shape), size).map_err(|_| wrong.clone())?;
    let inner = match part.inner(body.shape) {
        Some(inner) => Some(polygon(joint, inner, size).map_err(|_| wrong.clone())?),
        None => None,
    };
    Ok(Some(AdjoiningLoops {
        outer,
        inner,
        below: place == Side::Below,
    }))
}
