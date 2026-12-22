// BoltJointCheck - crates/bjc-fem/src/cone_bearing.rs
// Contact between a countersunk head and the cone of its countersink.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A countersunk head presses on the cone of its countersink along the
//! normal of the cone, so the plate takes a radial wedge force beside the
//! axial one: with the half angle theta and the coefficient of friction
//! mu_K under the head, the radial share of the bearing pressure is
//! (cos theta - mu_K sin theta) / (sin theta + mu_K cos theta) of the
//! axial one while the head slides down the cone, about 0.8 for a
//! countersink of 90 degrees and mu_K = 0.12.
//!
//! Every node of the plate on the cone between the edges of the bearing
//! ring gets a node of the head at the same place. The nodes of the head
//! move with the reference point of the head like a rigid body, and a
//! contact pair joins each of them to its node of the plate. The pair
//! has the normal of the cone and the coefficient of friction under the
//! head, so it carries pressure across the cone and friction along it,
//! and it opens where the head lifts. The pairs count as one interface
//! after the interfaces of the plates, like the bearing pairs of solid
//! bolts.

use std::collections::HashMap;

use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;
use fem_contact::{Model, Pair};

use crate::cone::{fitted, Fitted};
use crate::contact::STIFFNESS;
use crate::imported_sets::boundary;
use crate::mesh::Mesh;

/// Area that every node on the cone stands for. A face of six nodes is
/// taken as four triangles, so a corner stands for a twelfth and a
/// mid-side node for a quarter of its area.
fn node_areas(mesh: &Mesh, body: usize, cone: &Fitted, top: f64) -> HashMap<usize, f64> {
    let mut areas = HashMap::new();
    let touches = |node: &[f64; 3]| cone.touches(*node, top);
    for face in boundary(mesh, body) {
        let corners = [face[0], face[1], face[2]].map(|node| mesh.nodes[node]);
        let middle = [0, 1, 2].map(|axis| corners.iter().map(|node| node[axis]).sum::<f64>() / 3.0);
        if !corners.iter().all(touches) || !cone.bears(middle, top) {
            continue;
        }
        let area = triangle_area(corners);
        for (place, node) in face.iter().enumerate() {
            let share = if place < 3 { area / 12.0 } else { area / 4.0 };
            *areas.entry(*node).or_insert(0.0) += share;
        }
    }
    areas
}

fn triangle_area([a, b, c]: [[f64; 3]; 3]) -> f64 {
    let u = [0, 1, 2].map(|axis| b[axis] - a[axis]);
    let v = [0, 1, 2].map(|axis| c[axis] - a[axis]);
    let cross = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    (cross[0].powi(2) + cross[1].powi(2) + cross[2].powi(2)).sqrt() / 2.0
}

/// Frame of a pair at the node: first tangent around the axis, normal of
/// the cone out of the plate, second tangent down the cone.
pub(crate) fn frame(cone: &Fitted, node: [f64; 3]) -> [[f64; 3]; 3] {
    let along = [node[0] - cone.center[0], node[2] - cone.center[1]];
    let length = along[0].hypot(along[1]).max(f64::MIN_POSITIVE);
    let radial = [along[0] / length, along[1] / length];
    let sine = cone.cone.sine;
    let cosine = (1.0 - sine * sine).max(0.0).sqrt();
    let around = [-radial[1], 0.0, radial[0]];
    let normal = [-cosine * radial[0], sine, -cosine * radial[1]];
    let down = [
        around[1] * normal[2] - around[2] * normal[1],
        around[2] * normal[0] - around[0] * normal[2],
        around[0] * normal[1] - around[1] * normal[0],
    ];
    [around, normal, down]
}

/// The cone of the bolt with the height of the top face of the uppermost
/// body; none for a head without a cone. The extruding mesher keeps the
/// cone with the factor of its hole polygon, the free mesher meets the
/// round cone itself.
pub fn bolt_cone(mesh: &Mesh, joint: &Joint, bolt: usize) -> Option<(Fitted, f64)> {
    let top = stack_layers(joint).last()?[1];
    if let Some(found) = fitted(&mesh.frame).get(bolt).copied().flatten() {
        return Some((found, top));
    }
    let placed = joint.bolts();
    let placed = placed.get(bolt)?;
    let cone = joint.fasteners.get(placed.fastener)?.cone()?;
    let found = Fitted {
        cone,
        center: [placed.x, placed.z],
        scale: 1.0,
    };
    Some((found, top))
}

/// Adds a node of the head for every node of `plate` on the cone and
/// couples them rigidly to the reference point `point`; the coupling is
/// the head coupling of the bolt. Returns the contact pairs of the
/// interface `group`; none, and nothing added, where no face of the plate
/// bears on the cone.
pub fn couple_cone(
    model: &mut Model,
    mesh: &Mesh,
    (cone, top): (&Fitted, f64),
    plate: &[usize],
    point: [f64; 3],
    friction: f64,
    group: usize,
) -> Option<Vec<Pair>> {
    let body = mesh.bodies.len() - 1;
    let areas = node_areas(mesh, body, cone, top);
    if !plate.iter().any(|node| areas.contains_key(node)) {
        return None;
    }
    let mut heads = Vec::with_capacity(plate.len());
    let mut pairs = Vec::with_capacity(plate.len());
    for node in plate {
        let place = mesh.nodes[*node];
        let head = model.nodes.len();
        model.nodes.push(place);
        heads.push(head);
        let area = areas.get(node).copied().unwrap_or(0.0);
        if area <= 0.0 {
            continue;
        }
        pairs.push(Pair {
            lower: *node,
            upper: head,
            frame: frame(cone, place),
            area,
            stiffness: STIFFNESS,
            friction,
            blend: None,
            group,
        });
    }
    model.couple(point, &heads);
    Some(pairs)
}
