// BoltJointCheck - crates/bjc-fem/src/tet/ring_share.rs
// Meshed share of the bearing rings of head and nut in a free mesh.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rings of the input reach from the hole to the bearing diameter, on
//! the cone of a countersink from the inner to the outer edge of its ring.
//! Where an edge of the body or a neighbour cuts a ring, or where the mesh
//! has no edges along it, its faces cover another area. The areas count as
//! they show in the plan.

use std::f64::consts::PI;

use bjc_core::model::Joint;

use crate::mesh::{CutRing, Mesh};
use crate::solid_tie::faces_in;

/// Relative difference of the areas that the report names.
const NAMED: f64 = 0.03;

/// Area in the plan of the faces of the body whose nodes all lie in `set`.
fn covered(mesh: &Mesh, body: usize, set: &[usize]) -> f64 {
    let elements = &mesh.elements[mesh.bodies[body].elements.clone()];
    let area = |nodes: [usize; 6]| {
        let [a, b, c] = [nodes[0], nodes[1], nodes[2]].map(|node| mesh.nodes[node]);
        let [u, v] = [b, c].map(|other| [other[0] - a[0], other[2] - a[2]]);
        (u[0] * v[1] - u[1] * v[0]).abs() / 2.0
    };
    let faces = faces_in(elements, set, mesh.nodes.len());
    faces.iter().map(|face| area(face.nodes)).sum()
}

/// The rings whose meshed area leaves that of the input.
pub fn cut_rings(mesh: &Mesh, joint: &Joint) -> Vec<CutRing> {
    let last = mesh.bodies.len() - 1;
    let mut found = Vec::new();
    for (bolt, place) in joint.bolts().iter().enumerate() {
        let kind = &joint.fasteners[place.fastener];
        let ring = |diameter: f64| PI / 4.0 * (diameter.powi(2) - kind.hole_diameter.powi(2));
        let head = match kind.cone() {
            Some(cone) => cone.projected_area(),
            None => ring(kind.head_diameter),
        };
        let sets = &mesh.bolts[bolt];
        let mut sides = vec![(false, last, &sets.head, head)];
        if joint.assembly.has_nut() {
            sides.push((true, 0, &sets.nut, ring(kind.nut.bearing_diameter)));
        }
        for (nut, body, set, whole) in sides {
            let share = covered(mesh, body, set) / whole;
            crate::trace::line(|| format!("tet mesh: bolt {bolt} nut {nut} ring {share:.3}"));
            if (share - 1.0).abs() > NAMED {
                found.push(CutRing { bolt, nut, share });
            }
        }
    }
    found
}
