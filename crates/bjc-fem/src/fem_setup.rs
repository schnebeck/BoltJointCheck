// BoltJointCheck - crates/bjc-fem/src/fem_setup.rs
// Model of a joint: bearing rings of the bolts, held face and load face.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every bolt has two reference points: number 2 i at its foot and number
//! 2 i + 1 under its head. They are distributing couplings of the bearing
//! rings, or rigid ones where the settings of the joint ask for them. A
//! countersunk head of a beam bolt bears on its cone through contact
//! pairs instead (see `cone_bearing`). The
//! held face is held as the module `support` describes, wholly or along
//! its surface only. The load face follows one more reference point like
//! a rigid body; the loads of the joint act there. A node belongs to one
//! of these sets only: the bearing rings come first, then the held face,
//! then the load face. The held face and the load face lie on different
//! bodies, so the loads pass through the joint.

use bjc_core::fem::{BodyFace, Face, HeadCoupling};
use bjc_core::model::Joint;
use fem_contact::{Dof, Model, Pair};

use crate::cone_bearing::{bolt_cone, couple_cone};
use crate::fem_bolts::FemBolt;
use crate::finding::Finding;
use crate::joint_model::joint_model;
use crate::mesh::Mesh;

pub struct Setup {
    pub model: Model,
    /// Reference point of the load face with its place.
    pub load: Option<(usize, [f64; 3])>,
    /// Contact pairs between countersunk heads and their cones, each with
    /// the index of its bolt.
    pub cone_pairs: Vec<(usize, Pair)>,
    /// Sign of the loads at the load face. The loads of a joint pull at
    /// its upper part; a load face below the held body takes the opposite
    /// loads, which strain the joint in the same way.
    pub sense: f64,
}

fn face_nodes(mesh: &Mesh, place: BodyFace) -> Result<&[usize], Finding> {
    let faces = mesh.faces.get(place.body).ok_or(Finding::Setup)?;
    Ok(match place.face {
        Face::Bottom => &faces.bottom,
        Face::Top => &faces.top,
        Face::Outer => &faces.outer,
        Face::End => &faces.end,
        Face::AdjoiningOuter => &faces.adjoining_outer,
        Face::AdjoiningInner => &faces.adjoining_inner,
    })
}

/// Nodes of the set that no earlier set has taken; they are taken now.
fn claim(nodes: &[usize], taken: &mut [bool]) -> Vec<usize> {
    let free: Vec<usize> = nodes.iter().copied().filter(|node| !taken[*node]).collect();
    for node in &free {
        taken[*node] = true;
    }
    free
}

/// How the model is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    /// The held face and the load face of the joint.
    Faces,
    /// The foot of the first bolt, rigidly coupled, in its six motions.
    Foot,
    /// Three nodes of the lowest face, statically determinate (see
    /// `free_hold`).
    Points,
}

/// Builds the model, held as `hold` says.
pub fn build(mesh: &Mesh, joint: &Joint, bolts: &[FemBolt], hold: Hold) -> Result<Setup, Finding> {
    let ends = hold == Hold::Foot;
    let mut model = joint_model(mesh, joint);
    let mut taken = vec![false; mesh.nodes.len()];
    // The rings of a solid bolt only measure the motion of the plates.
    let solid = bolts.iter().any(|bolt| bolt.solid.is_some());
    let spread = joint.fem.coupling == HeadCoupling::Distributing || solid;
    let mut cone_pairs = Vec::new();
    for (bolt, beam) in bolts.iter().enumerate() {
        let sets = &mesh.bolts[bolt];
        let below = if sets.nut.is_empty() {
            &sets.thread
        } else {
            &sets.nut
        };
        for (nodes, point) in [(below, beam.foot), (&sets.head, beam.head)] {
            let free = claim(nodes, &mut taken);
            if free.len() != nodes.len() || free.is_empty() {
                return Err(Finding::BoltSets { bolt });
            }
            // The held foot of the first bolt stays rigid: a distributing
            // coupling has no motions of its own to hold.
            let held = ends && bolt == 0 && point == beam.foot;
            let on_cone = point == beam.head && beam.solid.is_none();
            let cone = bolt_cone(mesh, joint, bolt).filter(|_| on_cone);
            let friction = joint.fasteners[beam.fastener].friction_head;
            let group = mesh.interfaces.len();
            let coupled = cone.and_then(|(cone, top)| {
                couple_cone(
                    &mut model,
                    mesh,
                    (&cone, top),
                    &free,
                    point,
                    friction,
                    group,
                )
            });
            if let Some(pairs) = coupled {
                let count = pairs.len();
                crate::trace::line(|| format!("bolt {bolt}: {count} pairs on the cone"));
                cone_pairs.extend(pairs.into_iter().map(|pair| (bolt, pair)));
            } else if cone.is_some() {
                return Err(Finding::Countersink { bolt });
            } else if spread && !held {
                model.couple_spread(point, &free);
            } else {
                model.couple(point, &free);
            }
        }
    }
    if hold == Hold::Points {
        crate::free_hold::determinate(&mut model, mesh, joint, &taken)?;
    }
    if hold != Hold::Faces {
        let hold = |component: usize| {
            let foot = Dof::Reference {
                coupling: 0,
                component,
            };
            (foot, 0.0)
        };
        if ends {
            model.supports.extend((0..6).map(hold));
        }
        return Ok(Setup {
            model,
            load: None,
            cone_pairs,
            sense: 1.0,
        });
    }
    let support = joint.fem.support_face();
    let load = joint.fem.load_face(&joint.bodies);
    if support.body == load.body {
        return Err(Finding::Setup);
    }
    let held = claim(face_nodes(mesh, support)?, &mut taken);
    let loaded = claim(face_nodes(mesh, load)?, &mut taken);
    if held.is_empty() || loaded.is_empty() {
        return Err(Finding::Setup);
    }
    crate::support::hold(&mut model, joint, support, &held, joint.fem.cross_section)?;
    let point = joint.loads.first().map_or([0.0; 3], |load| load.point);
    let reference = model.couple(point, &loaded);
    Ok(Setup {
        model,
        load: Some((reference, point)),
        cone_pairs,
        sense: if load.body < support.body { -1.0 } else { 1.0 },
    })
}
