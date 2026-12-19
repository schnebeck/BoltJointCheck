// BoltJointCheck - crates/bjc-fem/src/check_rings.rs
// Mesh check, part three: the areas of the bearing rings.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A whole ring has the area between the polygons of hole and bearing
//! diameter. A ring that an edge of its body, a counterbore or the ring of
//! a neighbour cuts, or that follows a loop next to it, is measured against
//! the area that its polygons, the outline of the body and the neighbours
//! leave of it, found by sampling.

use std::f64::consts::TAU;

use bjc_core::geometry::edge_distance;
use bjc_core::model::{Body, Joint};

use crate::check_measure::MEASURE_TOLERANCE;
use crate::finding::Finding;
use crate::frame::{BoltRings, Frame};
use crate::mesh::{CutRing, Mesh};
use crate::outline::{distance, Point, Ring};

/// Largest difference between a cut ring and its sampled area, as a share
/// of the whole ring: the border to the ring of a neighbour runs along
/// triangle edges in the mesh and along a curve in the sample.
pub const CUT_TOLERANCE: f64 = 0.06;
/// A ring is listed when its meshed area leaves the area of the input by
/// more than this share.
pub const WHOLE_SHARE: f64 = 0.005;
/// Sample points around the ring and across its width.
const RAYS: usize = 180;
const STEPS: usize = 32;
/// Share of the hole radius at which the sample rays start: inside every
/// polygon of the hole.
const START: f64 = 0.8;

fn side(rings: &BoltRings, nut: bool) -> &Ring {
    if nut {
        rings.nut_ring()
    } else {
        &rings.head
    }
}

/// Whether the point bears for `bolt`: between the polygons of its hole
/// and its ring, on the body, outside the holes and counterbores of the
/// other bolts, and not deeper in the ring of another bolt than in its own.
fn bears(frame: &Frame, body: &Body, bolt: usize, nut: bool, point: Point) -> bool {
    let own = side(&frame.bolts[bolt], nut);
    if !own.contains(point) || frame.bolts[bolt].hole.contains(point) {
        return false;
    }
    let sunk = !nut && frame.bolts[bolt].counterbore.is_some();
    if sunk {
        return true;
    }
    if edge_distance(body, point[0], point[1]) < 0.0 {
        return false;
    }
    let power = |ring: &Ring| distance(ring.center, point).powi(2) - ring.radius.powi(2);
    let taken = |(other, rings): (usize, &BoltRings)| {
        let apart = distance(rings.hole.center, point);
        let sink = rings.counterbore.as_ref().filter(|_| !nut);
        let open = sink.map_or(rings.hole.radius, |sink| sink.0.radius);
        let rival = side(rings, nut);
        let level = nut || rings.counterbore.is_none();
        let deeper = level && rival.contains(point) && power(rival) < power(own);
        other != bolt && (apart < open || deeper)
    };
    !frame.bolts.iter().enumerate().any(taken)
}

/// Area of the ring of the bolt that bears, from sample points on rays.
fn sampled(frame: &Frame, body: &Body, bolt: usize, nut: bool) -> f64 {
    let rings = &frame.bolts[bolt];
    let (inner, outer) = (START * rings.hole.radius, side(rings, nut).reach);
    let center = rings.hole.center;
    let width = (outer - inner) / STEPS as f64;
    let mut area = 0.0;
    for step in 0..STEPS {
        let radius = inner + (step as f64 + 0.5) * width;
        let cell = radius * width * TAU / RAYS as f64;
        for ray in 0..RAYS {
            let angle = (ray as f64 + 0.5) * TAU / RAYS as f64;
            let point = [
                center[0] + radius * angle.cos(),
                center[1] + radius * angle.sin(),
            ];
            if bears(frame, body, bolt, nut, point) {
                area += cell;
            }
        }
    }
    area
}

/// The meshed bearing ring of every bolt has the area of the whole ring or,
/// where the ring is cut, the area the input leaves of it. The result
/// lists the cut rings.
pub fn bearing_areas(mesh: &Mesh, joint: &Joint) -> Result<Vec<CutRing>, Finding> {
    let mut cut = Vec::new();
    let (Some(first), Some(last)) = (joint.bodies.first(), joint.bodies.last()) else {
        return Ok(cut);
    };
    for (bolt, sets) in mesh.bolts.iter().enumerate() {
        let rings = &mesh.frame.bolts[bolt];
        let sides = [
            (false, last, &sets.head_triangles, rings.head_whole),
            (true, first, &sets.nut_triangles, rings.nut_whole),
        ];
        for (nut, body, triangles, whole) in sides {
            if nut && !joint.assembly.has_nut() {
                continue;
            }
            let ring = side(rings, nut);
            let found: f64 = triangles
                .iter()
                .map(|triangle| mesh.plan.area(*triangle))
                .sum();
            let full = ring.area() - rings.hole.area();
            let nominal = TAU / 2.0 * (ring.radius.powi(2) - rings.hole.radius.powi(2));
            let (expected, tolerance) = if whole {
                (full, MEASURE_TOLERANCE * full)
            } else {
                (
                    sampled(&mesh.frame, body, bolt, nut),
                    CUT_TOLERANCE * nominal,
                )
            };
            if (found - expected).abs() > tolerance || found <= 0.0 {
                return Err(Finding::BearingArea {
                    bolt,
                    expected,
                    found,
                });
            }
            if !whole && (found / nominal - 1.0).abs() > WHOLE_SHARE {
                cut.push(CutRing {
                    bolt,
                    nut,
                    share: found / nominal,
                });
            }
        }
    }
    Ok(cut)
}
