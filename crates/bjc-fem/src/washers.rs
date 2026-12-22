// BoltJointCheck - crates/bjc-fem/src/washers.rs
// Washers under head and nut as bodies of their own.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A washer is a ring of its hole diameter d_1, outside diameter d_2 and
//! thickness h_S on the plate under the head or under the nut. It is
//! meshed like a solid bolt (see `solid_mesh`), with a ring at the bearing
//! diameter of head or nut, and appended to the mesh of the plates. The
//! head or the nut bears on that inner part of the washer, so the bearing
//! set of the bolt moves onto the washer and the clamp length of the
//! model grows by h_S, as in VDI 2230 Blatt 1, where the washers belong to
//! the clamped parts. The washer lies on the plate through contact pairs
//! with the coefficient of friction under the head: it carries pressure,
//! slides beyond friction and lifts where the plate bends away. The pairs
//! count as one interface after the interfaces of the plates.

use std::f64::consts::PI;
use std::ops::Range;

use bjc_core::model::Joint;
use fem_contact::{Elastic, Model, Pair};

use crate::chamfers::chamfer_radius;
use crate::contact::STIFFNESS;
use crate::finding::Finding;
use crate::imported_sets::{boundary, faces_on};
use crate::joint_model::POISSON;
use crate::mesh::Mesh;
use crate::solid_couple::bearing_pairs;
use crate::solid_mesh::solid_mesh;
use crate::solid_tie::{faces_in, ties};
use crate::washer_outline::outline;

/// Distance over h_S within which a washer node finds the plate face.
const REACH: f64 = 0.5;

/// A washer in the mesh with the nodes that lie on the plate.
#[derive(Debug, Clone, PartialEq)]
pub struct WasherPart {
    pub elements: Range<usize>,
    pub modulus: f64,
    /// Nodes of the face on the plate and of the plate face under them.
    pub lying: Vec<usize>,
    pub plate: Vec<usize>,
    /// Whether the washer lies on top of the plate, under the head.
    pub under_head: bool,
    pub reach: f64,
    /// Area of the washer on the plate.
    pub area: f64,
    /// Coefficient of friction under the head of the bolt.
    pub friction: f64,
}

/// Appends the washers of every bolt to the mesh and moves the bearing
/// sets of head and nut onto them.
pub fn append(joint: &Joint, mesh: &mut Mesh) -> Result<Vec<WasherPart>, Finding> {
    let kind = joint.assembly.joint_kind;
    let mut parts = Vec::new();
    for (bolt, place) in joint.bolts().iter().enumerate() {
        let fastener = &joint.fasteners[place.fastener];
        let axis = [place.x, place.z];
        let head = fastener
            .washer_head
            .as_ref()
            .filter(|_| fastener.cone().is_none());
        let sides = [
            (head, true, fastener.head_diameter / 2.0),
            (
                fastener.nut_washer(kind),
                false,
                fastener.nut.bearing_diameter / 2.0,
            ),
        ];
        for (washer, under_head, bearing) in sides {
            let Some(washer) = washer.filter(|washer| washer.usable()) else {
                continue;
            };
            // The washer lies where head or nut bear on the plate.
            let sets = mesh.bolts.get(bolt).ok_or(Finding::BoltSets { bolt })?;
            let set = if under_head { &sets.head } else { &sets.nut };
            let plane = set.first().map(|node| mesh.nodes[*node][1]);
            let plane = plane.ok_or(Finding::BoltSets { bolt })?;
            let span = if under_head {
                [plane, plane + washer.thickness]
            } else {
                [plane - washer.thickness, plane]
            };
            let chamfer = chamfer_radius(joint, bolt);
            let rings = [bearing, chamfer];
            let local = solid_mesh(&outline(joint, washer, axis, span, rings));
            let offset = mesh.nodes.len();
            let start = mesh.elements.len();
            mesh.nodes.extend(&local.nodes);
            let shifted = |element: &[usize; 10]| element.map(|node| node + offset);
            mesh.elements.extend(local.elements.iter().map(shifted));
            mesh.report.nodes += local.nodes.len();
            mesh.report.elements += local.elements.len();
            let tolerance = 1e-6 * washer.outer;
            let radius = |node: &[f64; 3]| (node[0] - place.x).hypot(node[2] - place.z);
            let on = |height: f64, within: f64| {
                let nodes = (offset..mesh.nodes.len()).filter(|node| {
                    let at = mesh.nodes[*node];
                    (at[1] - height).abs() <= tolerance && radius(&at) <= within + tolerance
                });
                nodes.collect::<Vec<usize>>()
            };
            let [lying_at, bearing_at] = if under_head { span } else { [span[1], span[0]] };
            let bearing_nodes = on(bearing_at, bearing);
            // A chamfer at the hole keeps the washer off the plate within it.
            let inside = chamfer * (1.0 - 1e-6);
            let mut lying = on(lying_at, washer.outer / 2.0);
            lying.retain(|node| radius(&mesh.nodes[*node]) >= inside);
            let plate_body = if under_head { mesh.bodies.len() - 1 } else { 0 };
            let faces = boundary(mesh, plate_body);
            let level = |node: [f64; 3]| (node[1] - lying_at).abs() <= tolerance;
            // The plate has no edges along the washer: every face under it
            // counts, so each node of the washer lies on one. Where the
            // washer bears follows from its own nodes.
            let outer = washer.outer / 2.0;
            let reached: Vec<[usize; 6]> = faces
                .into_iter()
                .filter(|face| {
                    let corners = [face[0], face[1], face[2]].map(|node| mesh.nodes[node]);
                    let middle: [f64; 3] = std::array::from_fn(|axis| {
                        corners.iter().map(|node| node[axis]).sum::<f64>() / 3.0
                    });
                    let wide = corners
                        .iter()
                        .map(|node| (node[0] - middle[0]).hypot(node[2] - middle[2]))
                        .fold(0.0, f64::max);
                    radius(&middle) - wide <= outer
                })
                .collect();
            let plate = faces_on(&reached, mesh, level, |_| true);
            if bearing_nodes.is_empty() || lying.is_empty() || plate.is_empty() {
                return Err(Finding::BoltSets { bolt });
            }
            let sets = mesh.bolts.get_mut(bolt).ok_or(Finding::BoltSets { bolt })?;
            if under_head {
                sets.head = bearing_nodes;
            } else {
                sets.nut = bearing_nodes;
            }
            parts.push(WasherPart {
                elements: start..mesh.elements.len(),
                modulus: washer.modulus,
                lying,
                plate,
                under_head,
                reach: REACH * washer.thickness,
                area: PI * (outer.powi(2) - inside.max(washer.inner / 2.0).powi(2)),
                friction: fastener.friction_head,
            });
        }
    }
    Ok(parts)
}

/// Gives the washer elements their material.
pub fn materials(model: &mut Model, parts: &[WasherPart]) {
    for part in parts {
        model.materials.push(Elastic {
            modulus: part.modulus,
            poisson: POISSON,
        });
        let material = model.materials.len() - 1;
        for element in part.elements.clone() {
            model.element_material[element] = material;
        }
    }
}

/// Contact pairs between the washers and the plates with the coefficient
/// of friction under the head of every bolt.
pub fn pairs(mesh: &Mesh, parts: &[WasherPart]) -> Vec<Pair> {
    let plates = parts
        .first()
        .map_or(mesh.elements.len(), |part| part.elements.start);
    let interface = mesh.interfaces.len();
    let mut found = Vec::new();
    for part in parts {
        let faces = faces_in(&mesh.elements[..plates], &part.plate, mesh.nodes.len());
        let mut lying = ties(&mesh.nodes, &faces, &part.lying, part.reach);
        let share = part.area / lying.len().max(1) as f64;
        for tie in &mut lying {
            tie.stiffness = STIFFNESS * share;
        }
        found.extend(bearing_pairs(
            &lying,
            part.under_head,
            interface,
            part.friction,
        ));
    }
    found
}
