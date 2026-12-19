// BoltJointCheck - crates/bjc-fem/src/pair_areas.rs
// The coincident node pairs of the interfaces with the areas they stand for.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use fem_contact::Pair;

use crate::contact::joint_pair;
use crate::mesh::Mesh;

/// The pairs of all interfaces with the coefficient of friction
/// `friction`. A face of six nodes is taken as four triangles, so a corner
/// stands for a twelfth and a mid-side node for a quarter of its area.
pub fn pairs(mesh: &Mesh, friction: f64) -> Vec<Pair> {
    let mut found = Vec::new();
    for (index, interface) in mesh.interfaces.iter().enumerate() {
        let mut areas: HashMap<usize, f64> = HashMap::new();
        for triangle in &interface.triangles {
            let Some(face) = mesh.face(interface.upper, *triangle, 0) else {
                continue;
            };
            let area = mesh.plan.area(*triangle).abs();
            for (place, node) in face.iter().enumerate() {
                let share = if place < 3 { area / 12.0 } else { area / 4.0 };
                *areas.entry(*node).or_insert(0.0) += share;
            }
        }
        for [lower, upper] in &interface.pairs {
            if let Some(area) = areas.get(upper) {
                found.push(joint_pair([*lower, *upper], *area, index, friction, None));
            }
        }
    }
    found
}
