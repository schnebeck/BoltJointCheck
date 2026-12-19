// BoltJointCheck - crates/bjc-fem/src/joint_model.rs
// Starts the model of a meshed joint: one material per body.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::Joint;
use fem_contact::Elastic;
use fem_contact::Model;

use crate::mesh::Mesh;

/// Poisson ratio of the bolts, which are of steel.
pub const POISSON: f64 = bjc_core::material::STEEL_POISSON;

/// Model of the whole mesh with modulus and Poisson ratio of every body
/// and without couplings, supports and loads.
pub fn joint_model(mesh: &Mesh, joint: &Joint) -> Model {
    let elastic = |body: &bjc_core::model::Body| Elastic {
        modulus: body.material.modulus,
        poisson: body.material.poisson,
    };
    let mut element_material = vec![0; mesh.elements.len()];
    for (body, part) in mesh.bodies.iter().enumerate() {
        for element in part.elements.clone() {
            element_material[element] = body;
        }
    }
    Model {
        nodes: mesh.nodes.clone(),
        elements: mesh.elements.clone(),
        materials: joint.bodies.iter().map(elastic).collect(),
        element_material,
        ..Model::default()
    }
}
