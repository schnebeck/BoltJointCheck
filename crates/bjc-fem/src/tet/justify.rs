// BoltJointCheck - crates/bjc-fem/src/tet/justify.rs
// Geometric reasons by which the free mesher may refuse a joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A refusal of the free mesher is justified only by the geometry of the
//! joint, which these checks test without meshing:
//!
//! * too many points: the estimate of the surface points at the deepest
//!   bound of the edge length by the thickness exceeds the limit (`thin`);
//! * a wedge: loops of two bodies or structures, or a hole and an outline,
//!   come closer than one edge length without being one loop. Between such
//!   loops the faces meet at a small angle or leave a strip far thinner than
//!   the edge length; the polygons of the circles there may cost a body a
//!   few percent of its volume, and the recovery of the surface in the
//!   tetrahedra may not end, which is a known limit of the mesher;
//! * a countersunk head: the free mesher leaves the cone of the countersink
//!   to the extruding mesher, a known limit of the mesher.

use bjc_core::model::Joint;

use crate::finding::Finding;
use crate::frame::Frame;
use crate::outline::{distance, Point};
use crate::tet::thin::{estimate, over, DEEPEST};

/// Distance of loops, as share of the largest edge length, below which they
/// form a wedge.
const CLOSE: f64 = 1.0;

/// Distance of the point from the closed loop.
fn gap(point: Point, points: &[Point]) -> f64 {
    let mut least = f64::MAX;
    for at in 0..points.len() {
        let [from, to] = [points[at], points[(at + 1) % points.len()]];
        let axis = [to[0] - from[0], to[1] - from[1]];
        let length = axis[0] * axis[0] + axis[1] * axis[1];
        let offset = [point[0] - from[0], point[1] - from[1]];
        let share = if length > 0.0 {
            ((offset[0] * axis[0] + offset[1] * axis[1]) / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        least = least.min(distance(
            point,
            [from[0] + share * axis[0], from[1] + share * axis[1]],
        ));
    }
    least
}

/// Outline loops of every body with the body, and the hole loops as their
/// own owners.
fn loops(frame: &Frame) -> Vec<(usize, Vec<Point>)> {
    let mut all = Vec::new();
    for (body, region) in frame.regions.iter().enumerate() {
        all.push((body, region.outer.clone()));
        all.extend(region.bore.iter().map(|ring| (body, ring.points.clone())));
        if let Some(part) = &region.adjoining {
            let structure = frame.regions.len() + body;
            all.push((structure, part.outer.clone()));
            all.extend(part.inner.iter().map(|inner| (structure, inner.clone())));
        }
    }
    let first = 2 * frame.regions.len();
    for (bolt, rings) in frame.bolts.iter().enumerate() {
        all.push((first + bolt, rings.hole.points.clone()));
    }
    all
}

/// Whether loops of different owners come closer than `CLOSE` edge lengths
/// without being one loop.
pub fn wedge(frame: &Frame, largest: f64) -> bool {
    let all = loops(frame);
    for (at, (owner, one)) in all.iter().enumerate() {
        for (other, two) in all[at + 1..].iter() {
            if owner == other || one == two || one.is_empty() || two.is_empty() {
                continue;
            }
            let near = one.iter().any(|point| gap(*point, two) < CLOSE * largest);
            if near {
                return true;
            }
        }
    }
    false
}

/// How a refusal by the free mesher stands to the geometry of the joint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// The geometry asks for more points than the limit or loses volume
    /// between close loops within `LOSS`.
    Justified,
    /// A known limit of the mesher: a wedge between close loops where the
    /// recovery of the surface does not end or a body loses more volume, a
    /// surface whose loops do not close into walls, or a mesh over the point
    /// limit that the estimate of the surface points does not foresee.
    Limitation,
    /// Nothing in the geometry explains the refusal.
    Wrong,
}

/// Share of the volume of a body that a mesh between close loops may lose.
const LOSS: f64 = 0.05;

/// The verdict on the refusal of the joint at the grade the joint names.
pub fn judge(joint: &Joint, finding: &Finding) -> Verdict {
    let (grade, segments) = crate::tet::build::grade(joint.fem.mesh);
    let deepest = crate::tet::field::Grade {
        depth: DEEPEST,
        ..grade
    };
    let Ok((frame, largest)) = crate::tet::surface::frame_of(joint, grade, segments) else {
        return Verdict::Wrong;
    };
    let close = wedge(&frame, largest);
    match finding {
        Finding::NodeLimit { .. } if over(estimate(joint, deepest).0, true) => Verdict::Justified,
        Finding::Volume {
            expected, found, ..
        } if close && (found - expected).abs() <= LOSS * expected => Verdict::Justified,
        Finding::Triangulation | Finding::Volume { .. } if close => Verdict::Limitation,
        Finding::OpenSurface { .. } | Finding::NodeLimit { .. } | Finding::Countersink { .. } => {
            Verdict::Limitation
        }
        _ => Verdict::Wrong,
    }
}
