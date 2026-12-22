// BoltJointCheck - crates/bjc-fem/src/surface.rs
// Outer surface of the mesh with displacements and stresses, for display.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A face of a tetrahedron that no other tetrahedron shares lies on the
//! surface of its part. Bodies, washers and solid bolts have nodes of
//! their own, so the faces where they touch are surface faces too. The
//! surface keeps the corner triangles of those faces, turned so that their
//! normal points out of the material, and for every corner its place, its
//! displacement, the von Mises stress and the state of an interface pair
//! in both load steps. The stress at a corner is the mean over the
//! elements that share it, each taken at its centre. A bolt that the
//! calculation holds as a beam has no elements; it comes as a rod between
//! its foot and its head with their displacements.

use std::collections::HashMap;

use fem_contact::element::gradients;
use fem_contact::{Model, Pair};
use serde::{Deserialize, Serialize};

use crate::fem_bolts::FemBolt;
use crate::fem_setup::Setup;
use crate::mesh::Mesh;
use crate::steps::Steps;
use crate::washers::WasherPart;

/// What a triangle of the surface belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Part {
    /// A clamped body with its adjoining structure, by its index.
    Body(usize),
    Washer,
    /// A solid bolt, by the index of the bolt.
    Bolt(usize),
}

/// State of an interface at a point of the surface.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Contact {
    /// The point belongs to no interface pair.
    #[default]
    None,
    Open,
    /// Closed and sticking, with the pressure in N/mm^2.
    Sticking(f32),
    /// Closed and sliding, with the pressure in N/mm^2.
    Sliding(f32),
}

/// A bolt that the calculation holds as a beam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rod {
    /// Index of the bolt.
    pub bolt: usize,
    /// Foot and head point.
    pub ends: [[f32; 3]; 2],
    /// Displacement of foot and head under the preload and under the load.
    pub moves: [[[f32; 3]; 2]; 2],
}

/// The surface of the mesh, values in single precision.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Surface {
    pub points: Vec<[f32; 3]>,
    /// Displacement of every point under the preload and under the load.
    pub moves: [Vec<[f32; 3]>; 2],
    /// Von Mises stress at every point in both steps, in N/mm^2.
    pub stresses: [Vec<f32>; 2],
    /// Corners of every triangle, counter-clockwise seen from outside.
    pub triangles: Vec<[u32; 3]>,
    /// The part of every triangle.
    pub parts: Vec<Part>,
    /// State of the interfaces at every point in both steps.
    pub contacts: [Vec<Contact>; 2],
    /// The bolts held as beams.
    pub rods: Vec<Rod>,
}

/// Corner triangles of the faces of a tetrahedron, each with the corner
/// opposite to it.
const FACES: [([usize; 3], usize); 4] = [
    ([0, 1, 2], 3),
    ([0, 1, 3], 2),
    ([1, 2, 3], 0),
    ([0, 2, 3], 1),
];

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Triangles of the surface with the element each comes from, turned
/// outwards.
fn outer(model: &Model) -> Vec<([usize; 3], usize)> {
    let mut seen: HashMap<[usize; 3], Option<([usize; 3], usize)>> = HashMap::new();
    for (index, element) in model.elements.iter().enumerate() {
        for (corners, opposite) in FACES {
            let mut triangle = corners.map(|corner| element[corner]);
            let [a, b, c] = triangle.map(|node| model.nodes[node]);
            let normal = cross(sub(b, a), sub(c, a));
            if dot(normal, sub(model.nodes[element[opposite]], a)) > 0.0 {
                triangle.swap(1, 2);
            }
            let mut key = triangle;
            key.sort_unstable();
            seen.entry(key)
                .and_modify(|entry| *entry = None)
                .or_insert(Some((triangle, index)));
        }
    }
    let mut found: Vec<([usize; 3], usize)> = seen.into_values().flatten().collect();
    found.sort_unstable_by_key(|(_, element)| *element);
    found
}

/// Von Mises stress at the centre of the element under the displacements.
fn mises(model: &Model, element: usize, moves: &[[f64; 3]]) -> f64 {
    let nodes = model.elements[element];
    let places = nodes.map(|node| model.nodes[node]);
    let Some((slopes, _)) = gradients(&places, [0.25; 4]) else {
        return 0.0;
    };
    let mut strain = [[0.0; 3]; 3];
    for (node, slope) in nodes.iter().zip(slopes) {
        let shift = moves[*node];
        for row in 0..3 {
            for column in 0..3 {
                strain[row][column] +=
                    0.5 * (shift[row] * slope[column] + shift[column] * slope[row]);
            }
        }
    }
    let [lambda, mu] = model.materials[model.element_material[element]].lame();
    let trace = strain[0][0] + strain[1][1] + strain[2][2];
    let stress = |row: usize, column: usize| {
        let even = if row == column { lambda * trace } else { 0.0 };
        even + 2.0 * mu * strain[row][column]
    };
    let [sx, sy, sz] = [stress(0, 0), stress(1, 1), stress(2, 2)];
    let [xy, yz, zx] = [stress(0, 1), stress(1, 2), stress(2, 0)];
    let normal = (sx - sy).powi(2) + (sy - sz).powi(2) + (sz - sx).powi(2);
    (0.5 * normal + 3.0 * (xy * xy + yz * yz + zx * zx)).sqrt()
}

/// The part of every element: bodies, washers and solid bolts.
fn parts(mesh: &Mesh, washers: &[WasherPart], bolts: &[FemBolt]) -> Vec<Part> {
    let mut parts = vec![Part::Washer; mesh.elements.len()];
    for (index, body) in mesh.bodies.iter().enumerate() {
        parts[body.elements.clone()].fill(Part::Body(index));
    }
    for washer in washers {
        parts[washer.elements.clone()].fill(Part::Washer);
    }
    for (index, bolt) in bolts.iter().enumerate() {
        if let Some(solid) = &bolt.solid {
            parts[solid.elements.clone()].fill(Part::Bolt(index));
        }
    }
    parts
}

/// The surface of the model of `mesh` with the displacements of both
/// steps.
pub(crate) fn surface(
    setup: &Setup,
    (mesh, washers, bolts): (&Mesh, &[WasherPart], &[FemBolt]),
    (steps, pairs): (&Steps, &[Pair]),
) -> Surface {
    let model = &setup.model;
    let moves = steps
        .settled
        .each_ref()
        .map(|step| step.run.moves.as_slice());
    let parts = parts(mesh, washers, bolts);
    let part = |element: usize| parts.get(element).copied().unwrap_or(Part::Washer);
    let triangles = outer(model);
    let mut point_of: HashMap<usize, u32> = HashMap::new();
    let mut nodes = Vec::new();
    let mut result = Surface::default();
    for (triangle, element) in &triangles {
        let corners = triangle.map(|node| {
            *point_of.entry(node).or_insert_with(|| {
                nodes.push(node);
                (nodes.len() - 1) as u32
            })
        });
        result.triangles.push(corners);
        result.parts.push(part(*element));
    }
    let single = |value: [f64; 3]| value.map(|part| part as f32);
    result.points = nodes
        .iter()
        .map(|node| single(model.nodes[*node]))
        .collect();
    for step in 0..2 {
        result.moves[step] = nodes
            .iter()
            .map(|node| single(moves[step][*node]))
            .collect();
        let mut sums = vec![(0.0, 0usize); nodes.len()];
        for (element, corners) in model.elements.iter().enumerate() {
            let touched: Vec<u32> = corners[..4]
                .iter()
                .filter_map(|node| point_of.get(node).copied())
                .collect();
            if touched.is_empty() {
                continue;
            }
            let value = mises(model, element, moves[step]);
            for point in touched {
                let sum = &mut sums[point as usize];
                sum.0 += value;
                sum.1 += 1;
            }
        }
        result.stresses[step] = sums
            .iter()
            .map(|(sum, count)| (sum / (*count).max(1) as f64) as f32)
            .collect();
    }
    let samples = crate::surface_contact::samples(model, &triangles, &point_of);
    let interfaces = mesh.interfaces.len();
    result.contacts = crate::surface_contact::contacts((pairs, interfaces), steps, &samples);
    result.rods = crate::surface_rods::rods(bolts, steps);
    result
}
