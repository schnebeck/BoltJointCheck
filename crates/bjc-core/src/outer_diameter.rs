// BoltJointCheck - crates/bjc-core/src/outer_diameter.rs
// Substitutional outside diameter D_A of every bolt from the joint geometry.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.1.2.1, page 44.
//!
//! A body that is not cylindrical counts as a cylinder whose outside
//! diameter D_A is twice the mean edge distance in the interface. In a
//! multi-bolt joint the deformation body spreads at most to the edge of
//! the neighbouring holes, so D_A <= 2 t - d_h,neighbour with t the
//! distance to the nearest other bolt.
//!
//! The mean edge distance is the mean of the four distances from the bolt
//! axis to the edge of the interface along +x, -x, +z and -z. The interface
//! between two adjacent bodies is the area that both cover; a ray ends at
//! the first edge of either body. With several interfaces the smallest
//! value counts.

use crate::model::{Body, Joint, ShapeKind};
use crate::pattern::Bolt;

const DIRECTIONS: [[f64; 2]; 4] = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];

/// Distance from `point` along the unit vector `direction` to the edge of
/// a circle of radius `radius` around `centre`; the point lies inside.
fn to_circle(point: [f64; 2], direction: [f64; 2], centre: [f64; 2], radius: f64) -> f64 {
    let offset = [point[0] - centre[0], point[1] - centre[1]];
    let along = offset[0] * direction[0] + offset[1] * direction[1];
    let square = offset[0] * offset[0] + offset[1] * offset[1];
    let root = (along * along - square + radius * radius).max(0.0).sqrt();
    -along + root
}

/// Distance from `point` along `direction` to the first edge of the body
/// material; zero when the point lies outside it.
fn ray(body: &Body, point: [f64; 2], direction: [f64; 2]) -> f64 {
    let centre = [body.x, body.z];
    let outer = body.size_a / 2.0;
    match body.shape {
        ShapeKind::Rectangle => {
            let half = [body.size_a / 2.0, body.size_b / 2.0];
            let reach = |axis: usize| {
                let local = point[axis] - centre[axis];
                match direction[axis] {
                    step if step > 0.0 => half[axis] - local,
                    step if step < 0.0 => half[axis] + local,
                    _ => f64::INFINITY,
                }
            };
            reach(0).min(reach(1)).max(0.0)
        }
        ShapeKind::Disc => to_circle(point, direction, centre, outer),
        ShapeKind::Ring => {
            let out = to_circle(point, direction, centre, outer);
            let bore = body.size_b / 2.0;
            let offset = [point[0] - centre[0], point[1] - centre[1]];
            let along = offset[0] * direction[0] + offset[1] * direction[1];
            let square = offset[0] * offset[0] + offset[1] * offset[1];
            let reach = along * along - square + bore * bore;
            // The ray enters the bore at the nearer crossing ahead of it.
            let into_bore = -along - reach.max(0.0).sqrt();
            match reach > 0.0 && into_bore > 0.0 {
                true => out.min(into_bore),
                false => out,
            }
        }
    }
}

/// Twice the mean edge distance of `point` in the interface of the bodies
/// `lower` and `upper`.
fn interface_diameter(lower: &Body, upper: &Body, point: [f64; 2]) -> f64 {
    let reach =
        |direction: &[f64; 2]| ray(lower, point, *direction).min(ray(upper, point, *direction));
    let sum: f64 = DIRECTIONS.iter().map(reach).sum();
    2.0 * sum / DIRECTIONS.len() as f64
}

/// Largest D_A that the neighbours of bolt `index` leave: 2 t - d_h of the
/// nearest neighbour hole edge; none for a single bolt.
fn neighbour_limit(joint: &Joint, bolts: &[Bolt], index: usize) -> Option<f64> {
    let own = &bolts[index];
    let limit = |(other, bolt): (usize, &Bolt)| {
        let hole = joint.fasteners.get(bolt.fastener)?.hole_diameter;
        let spacing = (bolt.x - own.x).hypot(bolt.z - own.z);
        (other != index).then_some(2.0 * spacing - hole)
    };
    let limits = bolts.iter().enumerate().filter_map(limit);
    limits.reduce(f64::min)
}

/// D_A of every bolt of the joint in the order of `Joint::bolts`; none for
/// a bolt without an interface.
pub fn derived_outer_diameters(joint: &Joint) -> Vec<Option<f64>> {
    let bolts = joint.bolts();
    let derive = |index: usize| {
        let bolt = &bolts[index];
        let point = [bolt.x, bolt.z];
        let pairs = joint.bodies.windows(2);
        let edge = pairs
            .map(|pair| interface_diameter(&pair[0], &pair[1], point))
            .reduce(f64::min)?;
        let limit = neighbour_limit(joint, &bolts, index).unwrap_or(f64::INFINITY);
        Some(edge.min(limit))
    };
    (0..bolts.len()).map(derive).collect()
}
