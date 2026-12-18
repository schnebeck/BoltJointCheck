// MCalc - crates/mcalc-app/src/ui/mesh_rods.rs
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
//! the nearer end beyond them.

use mcalc_fem::surface::Rod;

use super::scene::Scene;

/// A triangle in the colour of its part with the outward normal of its
/// face.
pub struct Facet {
    pub corners: [[f64; 3]; 3],
    pub normal: [f64; 3],
    pub tint: [u8; 3],
}

fn shift(rod: &Rod, step: usize, height: f64) -> [f64; 3] {
    let [foot, head] = rod.ends.map(|end| f64::from(end[1]));
    let share = if head > foot {
        ((height - foot) / (head - foot)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let [low, high] = rod.moves[step];
    std::array::from_fn(|axis| {
        let (from, to) = (f64::from(low[axis]), f64::from(high[axis]));
        from + (to - from) * share
    })
}

/// Triangles of the bolts in `rods`, with the displacements of `step`
/// times `factor`.
pub fn facets(scene: &Scene, rods: &[Rod], step: usize, factor: f64) -> Vec<Facet> {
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
                    let by = shift(rod, step, point[1]);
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
