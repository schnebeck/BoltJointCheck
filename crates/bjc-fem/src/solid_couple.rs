// BoltJointCheck - crates/bjc-fem/src/solid_couple.rs
// Solid bolts in the model: materials, cut couplings, ties and bearing contact.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bolt elements get the modulus of the bolt. Two distributing
//! couplings of the cut faces take the preload (see `solid_cut`). The head
//! bearing face, the bearing face of the nut and the surface of the
//! engaged thread are tied to the plate faces next to them (see
//! `solid_tie`). A bearing is tied both ways, with half the springs each:
//! the bolt nodes to the plate faces and the plate nodes to the bearing
//! faces of the bolt, so neither of the two meshes decides alone how
//! stiff the seat is. With contact in the bearings, head and nut nodes become
//! contact pairs against those faces instead. On the cone of a countersunk
//! head the pairs take the normal of the cone.

use bjc_core::fem_solid::Bearing;
use bjc_core::model::Joint;
use fem_contact::kernel::{Base, Entry};
use fem_contact::Elastic;
use fem_contact::Model;
use fem_contact::{Blend, Pair};

use crate::cone_bearing::{bolt_cone, frame};
use crate::contact::{joint_pair, STIFFNESS};
use crate::fem_bolts::FemBolt;
use crate::finding::Finding;
use crate::joint_model::POISSON;
use crate::mesh::Mesh;
use crate::solid_tie::{faces_in, tie_entries, ties, Tie};

/// Gives the bolt elements their material and couples the cut faces.
pub fn couple(model: &mut Model, bolts: &mut [FemBolt]) {
    for bolt in bolts.iter_mut() {
        let Some(part) = bolt.solid.as_mut() else {
            continue;
        };
        model.materials.push(Elastic {
            modulus: part.modulus,
            poisson: POISSON,
        });
        let material = model.materials.len() - 1;
        for element in part.elements.clone() {
            model.element_material[element] = material;
        }
        let [x, z] = part.axis;
        let point = [x, part.levels[part.marks[2]], z];
        let lower: Vec<usize> = part.cut.iter().map(|pair| pair[0]).collect();
        part.spread = lower
            .iter()
            .map(|node| {
                let place = model.nodes[*node];
                (place[0] - x).powi(2) + (place[2] - z).powi(2)
            })
            .sum();
        let upper: Vec<usize> = part.cut.iter().map(|pair| pair[1]).collect();
        part.couplings = [
            model.couple_spread(point, &lower),
            model.couple_spread(point, &upper),
        ];
        let base = [x, part.levels[part.marks[0]], z];
        part.probe = model.couple_spread(base, &part.core);
    }
}

/// The bearing nodes of a bolt as contact pairs with the plate faces under
/// them; the bolt side is the upper one under the head, the lower one at
/// the nut.
pub(crate) fn bearing_pairs(
    found: &[Tie],
    head: bool,
    interface: usize,
    friction: f64,
) -> Vec<Pair> {
    let pair = |tie: &Tie| {
        let ends = if head {
            [tie.face[0], tie.node]
        } else {
            [tie.node, tie.face[0]]
        };
        let blend = Blend {
            nodes: tie.face,
            weights: tie.weights,
            upper: !head,
        };
        let area = tie.stiffness / STIFFNESS;
        joint_pair(ends, area, interface, friction, Some(blend))
    };
    found.iter().map(pair).collect()
}

/// Adds the springs that tie the bolts to the plates to the base entries;
/// each spring is scaled by `scale`. With contact in the bearings, head
/// and nut get contact pairs instead, numbered as one interface after the
/// interfaces of the plates.
pub fn tie(
    base: &mut Base,
    mesh: &Mesh,
    joint: &Joint,
    bolts: &[FemBolt],
    scale: f64,
) -> Result<Vec<Pair>, Finding> {
    let plate = bolts
        .iter()
        .filter_map(|bolt| bolt.solid.as_ref().map(|part| part.elements.start))
        .min()
        .unwrap_or(mesh.elements.len());
    let contact = joint.fem.solid.bearing == Bearing::Contact;
    let mut added: Vec<Entry> = Vec::new();
    let mut bearings = Vec::new();
    for (bolt, fem_bolt) in bolts.iter().enumerate() {
        let Some(part) = fem_bolt.solid.as_ref() else {
            continue;
        };
        let sets = &mesh.bolts[bolt];
        let friction = joint.fasteners[fem_bolt.fastener].friction_head;
        let pairs = [
            (&part.head, &sets.head, Some(true)),
            (&part.nut, &sets.nut, Some(false)),
            (&part.engaged, &sets.thread, None),
        ];
        let mut count = 0;
        for (nodes, set, bearing) in pairs {
            if nodes.is_empty() || set.is_empty() {
                continue;
            }
            let faces = faces_in(&mesh.elements[..plate], set, mesh.nodes.len());
            let found = ties(&mesh.nodes, &faces, nodes, part.reach);
            count += found.len();
            match (bearing, contact) {
                (Some(head), true) => {
                    let interface = mesh.interfaces.len();
                    let mut pairs = bearing_pairs(&found, head, interface, friction);
                    let cone = bolt_cone(mesh, joint, bolt).filter(|_| head);
                    if let Some((cone, _)) = cone {
                        for (pair, tie) in pairs.iter_mut().zip(&found) {
                            pair.frame = frame(&cone, mesh.nodes[tie.node]);
                        }
                    }
                    bearings.extend(pairs);
                }
                (Some(_), false) => {
                    let own = faces_in(
                        &mesh.elements[part.elements.clone()],
                        nodes,
                        mesh.nodes.len(),
                    );
                    let back = ties(&mesh.nodes, &own, set, part.reach);
                    let half = if back.is_empty() { 1.0 } else { 0.5 };
                    added.extend(tie_entries(base, &found, scale * half)?);
                    added.extend(tie_entries(base, &back, scale * half)?);
                }
                (None, _) => added.extend(tie_entries(base, &found, scale)?),
            }
        }
        crate::trace::line(|| format!("solid bolt {}: {count} tied nodes", fem_bolt.name));
        if count == 0 {
            return Err(Finding::BoltSets { bolt });
        }
    }
    let mut entries = std::mem::take(&mut base.entries);
    entries.extend(added);
    entries.sort_unstable_by_key(|entry| (entry.0, entry.1));
    let mut kept: Vec<Entry> = Vec::with_capacity(entries.len());
    for entry in entries {
        match kept.last_mut() {
            Some(last) if (last.0, last.1) == (entry.0, entry.1) => last.2 += entry.2,
            _ => kept.push(entry),
        }
    }
    base.entries = kept;
    Ok(bearings)
}
