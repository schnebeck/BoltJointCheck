// BoltJointCheck - crates/bjc-app/src/ui/mesh_rods.rs
// Bolts held as beams, drawn among the finite element mesh.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A bolt that the calculation holds as a beam has no elements. The mesh
//! view draws it with the shank, head, nut and washers of the model view,
//! moved with its two reference points: a point of the bolt takes the
//! displacement of foot and head, linear between their heights and that of
//! the nearer end beyond them. For the load alone the displacement of the
//! preload step comes off that of the load step.

use bjc_fem::surface::Rod;

use super::mesh_view::{MeshShown, LOAD_ALONE};
use super::scene::Scene;

/// A triangle in the colour of its part with the outward normal of its
/// face.
pub struct Facet {
    pub corners: [[f64; 3]; 3],
    pub normal: [f64; 3],
    pub tint: [u8; 3],
}

/// Displacement of foot and head in the step of `shown`.
fn ends(rod: &Rod, shown: MeshShown) -> [[f64; 3]; 2] {
    let at = |step: usize, end: usize| rod.moves[step][end].map(f64::from);
    std::array::from_fn(|end| match shown.step {
        LOAD_ALONE => {
            let (after, before) = (at(1, end), at(0, end));
            std::array::from_fn(|axis| after[axis] - before[axis])
        }
        step => at(step.min(1), end),
    })
}

fn shift(rod: &Rod, shown: MeshShown, height: f64) -> [f64; 3] {
    let [foot, head] = rod.ends.map(|end| f64::from(end[1]));
    let share = if head > foot {
        ((height - foot) / (head - foot)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let [low, high] = ends(rod, shown);
    std::array::from_fn(|axis| low[axis] + (high[axis] - low[axis]) * share)
}

/// Triangles of the bolts in `rods`, with the displacements of the step
/// of `shown` times `factor`.
pub fn facets(scene: &Scene, rods: &[Rod], shown: MeshShown, factor: f64) -> Vec<Facet> {
    let mut found = Vec::new();
    for (solid, owner) in scene.bolts.iter().zip(&scene.owners) {
        let Some(rod) = rods.iter().find(|rod| rod.bolt == *owner) else {
            continue;
        };
        for patch in &solid.patches {
            let Some([red, green, blue, _]) = patch.fill else {
                continue;
            };
            let moved: Vec<[f64; 3]> = patch
                .points
                .iter()
                .map(|point| {
                    let by = shift(rod, shown, point[1]);
                    std::array::from_fn(|axis| point[axis] + factor * by[axis])
                })
                .collect();
            for index in 1..moved.len().saturating_sub(1) {
                found.push(Facet {
                    corners: [moved[0], moved[index], moved[index + 1]],
                    normal: patch.normal,
                    tint: [red, green, blue],
                });
            }
        }
    }
    found
}
