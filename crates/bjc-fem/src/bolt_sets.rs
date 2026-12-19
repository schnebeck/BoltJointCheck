// BoltJointCheck - crates/bjc-fem/src/bolt_sets.rs
// Node sets of the bolts: bearing rings, thread region and hole walls.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::Joint;

use crate::cone::{bearing_nodes, fitted};
use crate::frame::BoltRings;
use crate::mesh::{BoltSets, Mesh};
use crate::outline::{distance, middle, Point, Ring};
use crate::sets::{sheet, strip};

/// Length of thread engaged in the first body: the bolt length left below
/// the clamped bodies, at most the thickness of the first body.
pub fn engagement(joint: &Joint, fastener: usize) -> f64 {
    let first = joint.bodies[0].thickness;
    let Some(kind) = joint.fasteners.get(fastener) else {
        return first;
    };
    let clamped: f64 = joint.bodies.iter().skip(1).map(|body| body.thickness).sum();
    let left = kind.length_below_bearing() - (clamped - kind.sunk_depth());
    if left.is_finite() && left > 0.0 {
        left.min(first)
    } else {
        first
    }
}

/// Power of the point against the circle: negative inside, and smaller the
/// deeper the point lies in a circle of the same size.
fn power(ring: &Ring, point: Point) -> f64 {
    distance(ring.center, point).powi(2) - ring.radius.powi(2)
}

/// Plan triangles of the body under the bearing ring of the bolt: under
/// the head, or under the nut with `nut`. Where the rings of two bolts
/// overlap, a triangle goes to the ring it lies deeper in. Under the head
/// only triangles count whose pile ends at the height the head bears on,
/// so the counterbore of a neighbour takes its part of the ring away.
fn under(mesh: &Mesh, bolt: usize, body: usize, nut: bool) -> Vec<usize> {
    let side = |rings: &'_ BoltRings| -> Ring {
        if nut {
            rings.nut_ring().clone()
        } else {
            rings.head.clone()
        }
    };
    let own = side(&mesh.frame.bolts[bolt]);
    let sunk = mesh.frame.bolts[bolt].counterbore.is_some();
    // A head in a counterbore bears below the heads on the surface.
    let level = |rings: &BoltRings| nut || rings.counterbore.is_some() == sunk;
    let rivals: Vec<Ring> = mesh
        .frame
        .bolts
        .iter()
        .enumerate()
        .filter(|(other, rings)| *other != bolt && level(rings))
        .map(|(_, rings)| side(rings))
        .filter(|ring| distance(ring.center, own.center) < ring.reach + own.reach)
        .collect();
    let top = mesh.bodies[body].levels.len() - 1;
    let inside = |triangle: &usize| {
        let center = mesh.plan.centroid(*triangle);
        let level = nut || sunk || mesh.pile(body, *triangle) == top;
        let deeper =
            |rival: &Ring| rival.contains(center) && power(rival, center) < power(&own, center);
        level && own.contains(center) && !rivals.iter().any(deeper)
    };
    mesh.plan.members[body]
        .iter()
        .copied()
        .filter(inside)
        .collect()
}

/// Bearing rings, thread region and hole walls of every bolt. `edges` holds
/// the boundary edges of the plan of every body.
pub(crate) fn bolt_sets(
    mesh: &Mesh,
    joint: &Joint,
    edges: &[Vec<(usize, usize)>],
) -> Vec<BoltSets> {
    let last = mesh.bodies.len() - 1;
    let fasteners: Vec<usize> = joint.bolts().iter().map(|bolt| bolt.fastener).collect();
    // A countersunk head bears on the cone of its countersink.
    let cones = fitted(&mesh.frame);
    let top = mesh.bodies[last].levels.last().copied().unwrap_or(0.0);
    let mut sets = Vec::new();
    for (index, rings) in mesh.frame.bolts.iter().enumerate() {
        let near = |edge: &&(usize, usize)| {
            let place = middle(mesh.plan.points[edge.0], mesh.plan.points[edge.1]);
            distance(place, rings.hole.center) <= rings.hole.reach * (1.0 + 1e-6)
        };
        let wall = |body: usize| {
            let own: Vec<(usize, usize)> = edges[body].iter().filter(near).copied().collect();
            strip(mesh, body, &own)
        };
        let walls: Vec<Vec<usize>> = (0..=last).map(wall).collect();
        let head_triangles = under(mesh, index, last, false);
        let head = match &cones[index] {
            Some(cone) => bearing_nodes(mesh, last, cone, top),
            None => sheet(mesh, last, &head_triangles, |triangle| {
                mesh.pile(last, triangle)
            }),
        };
        let nut_triangles = under(mesh, index, 0, true);
        let depth = engagement(joint, fasteners.get(index).copied().unwrap_or(0));
        let engaged = |node: &usize| mesh.nodes[*node][1] >= -depth * (1.0 + 1e-9);
        let with_nut = joint.assembly.has_nut();
        sets.push(BoltSets {
            head,
            head_triangles,
            nut_triangles: if with_nut {
                nut_triangles.clone()
            } else {
                Vec::new()
            },
            nut: if with_nut {
                sheet(mesh, 0, &nut_triangles, |_| 0)
            } else {
                Vec::new()
            },
            thread: if with_nut {
                Vec::new()
            } else {
                walls[0].iter().copied().filter(engaged).collect()
            },
            walls,
        });
    }
    sets
}
