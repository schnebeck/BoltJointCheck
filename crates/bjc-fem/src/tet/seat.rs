// BoltJointCheck - crates/bjc-fem/src/tet/seat.rs
// Counterbores whose circle leaves the upper body take the frame polygon.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A counterbore is cut into the uppermost body. The frame keeps the
//! polygon of a counterbore inside the outline and outside the bore of that
//! body, but the circle itself may still reach across a nearby outline.
//! The opening in the upper face would then run into the outline, and the
//! floor of the counterbore would find no opening above it to bound a wall
//! with. Such a counterbore takes its frame polygon; every other one stays
//! a circle.

use crate::outline::Point;
use crate::tet::curves::{BodyCurves, Curve, Shapes};

/// Points on the circle of a counterbore tested against the body.
const PROBES: usize = 64;

/// Whether a point of the circle lies outside the outline of the body or
/// inside its bore.
fn leaves(body: &BodyCurves, center: Point, radius: f64) -> bool {
    let probe = |at: usize| {
        let angle = std::f64::consts::TAU * at as f64 / PROBES as f64;
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ]
    };
    let outside = |point: Point| {
        let bored = body.bore.as_ref().is_some_and(|bore| bore.contains(point));
        !body.outer.contains(point) || bored
    };
    (0..PROBES).map(probe).any(outside)
}

/// Gives every counterbore whose circle leaves the uppermost body its
/// frame polygon.
pub fn seat(shapes: &mut Shapes) {
    let Some(top) = shapes.bodies.last() else {
        return;
    };
    let mut seated = Vec::new();
    for bolt in &top.bolts {
        let Some((
            Curve::Circle {
                center,
                radius,
                polygon,
            },
            _,
        )) = &shapes.bolts[*bolt].sink
        else {
            continue;
        };
        if polygon.len() >= 3 && leaves(top, *center, *radius) {
            seated.push((*bolt, polygon.clone()));
        }
    }
    for (bolt, polygon) in seated {
        if let Some((sink, _)) = shapes.bolts[bolt].sink.as_mut() {
            *sink = Curve::Polygon(polygon);
        }
    }
}
