// BoltJointCheck - crates/bjc-fem/src/solid_tie.rs
// Nodes of the solid bolt tied to faces of the plates by stiff springs.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bolt has its own mesh, so its nodes do not meet the nodes of the
//! plates. A node of the bolt on a bearing face or on the engaged thread
//! is tied to the point of the plate surface nearest to it: three springs
//! pull its displacement to the displacement of that point, which the
//! six nodes of the plate face give through their shape functions. The
//! node lies off that point in the tapped hole, whose wall stands outside
//! the core of the thread, and on faces with curved edges. The
//! displacement then goes on from the point to the node with the gradient
//! that the four corners of the element behind the face give. A rigid turn
//! of bolt and plate strains no spring, and force and moment pass from one
//! to the other in full.
//!
//! The springs carry ten times the contact stiffness of the interface times
//! the face area each bolt node stands for. Stiffer springs hardly change
//! the bolt resilience delta_S: on an M12 between two plates ten times and
//! a hundred times stiffer ones lower it by 0.1 %.

use fem_contact::element::shapes;
use fem_contact::kernel::{Base, Entry};
use fem_contact::Dof;

use crate::contact::STIFFNESS;
use crate::finding::Finding;

/// Stiffness of a tie over the contact stiffness of the interface.
const TIE: f64 = 10.0;

/// A face of an element and the corner of the element opposite to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    /// Corners, then mid-side nodes.
    pub nodes: [usize; 6],
    pub apex: usize,
}

/// Corners and mid-side nodes of the four faces of a ten-node tetrahedron.
const FACES: [[usize; 6]; 4] = [
    [0, 1, 2, 4, 5, 6],
    [0, 1, 3, 4, 8, 7],
    [1, 2, 3, 5, 9, 8],
    [0, 2, 3, 6, 9, 7],
];
/// The corner opposite to each of these faces.
const APEX: [usize; 4] = [3, 2, 0, 1];

type Vector = [f64; 3];

/// A node of the bolt tied to a point of a plate face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tie {
    pub node: usize,
    pub face: [usize; 6],
    /// Shape function values of the face nodes at the point.
    pub weights: [f64; 6],
    /// Fourth corner of the element behind the face.
    pub apex: usize,
    /// What the way from the point to the node adds to the weights of the
    /// three corners of the face and gives the fourth one.
    pub lift: [f64; 4],
    /// Contact stiffness of the interface times the area of the node, in N/mm.
    pub stiffness: f64,
}

impl Tie {
    /// The nodes that lead the tied node, each once, and their weights.
    pub fn holders(&self) -> [(usize, f64); 7] {
        std::array::from_fn(|place| match place {
            0..3 => (self.face[place], self.weights[place] + self.lift[place]),
            3..6 => (self.face[place], self.weights[place]),
            _ => (self.apex, self.lift[3]),
        })
    }
}

fn sub(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Faces of the elements whose six nodes all lie in the set.
pub fn faces_in(elements: &[[usize; 10]], set: &[usize], count: usize) -> Vec<Face> {
    let mut inside = vec![false; count];
    for node in set {
        inside[*node] = true;
    }
    let mut found = Vec::new();
    for element in elements {
        for (face, apex) in FACES.iter().zip(APEX) {
            let nodes = face.map(|place| element[place]);
            if nodes.iter().all(|node| inside[*node]) {
                found.push(Face {
                    nodes,
                    apex: element[apex],
                });
            }
        }
    }
    found
}

/// Area coordinates of the point of the triangle nearest to `p`.
fn nearest(p: Vector, [a, b, c]: [Vector; 3]) -> [f64; 3] {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return [0.0, 1.0, 0.0];
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return [0.0, 0.0, 1.0];
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return [1.0 - t, t, 0.0];
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return [1.0 - t, 0.0, t];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return [0.0, 1.0 - t, t];
    }
    let total = va + vb + vc;
    [va / total, vb / total, vc / total]
}

fn cross(u: Vector, v: Vector) -> Vector {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

/// Change of the four volume coordinates of the element with the corners
/// `a`, `b`, `c` and `d` along the way `way`.
fn lift([a, b, c]: [Vector; 3], d: Vector, way: Vector) -> [f64; 4] {
    let (ab, ac, ad) = (sub(b, a), sub(c, a), sub(d, a));
    let volume = dot(ab, cross(ac, ad));
    let to_b = dot(way, cross(ac, ad)) / volume;
    let to_c = dot(way, cross(ad, ab)) / volume;
    let to_d = dot(way, cross(ab, ac)) / volume;
    [-(to_b + to_c + to_d), to_b, to_c, to_d]
}

fn area([a, b, c]: [Vector; 3]) -> f64 {
    let n = cross(sub(b, a), sub(c, a));
    0.5 * dot(n, n).sqrt()
}

/// Ties of the bolt nodes `nodes` to the faces. A node farther than
/// `reach` from every face stays free. The faces share their area evenly
/// among the tied nodes.
pub fn ties(points: &[Vector], faces: &[Face], nodes: &[usize], reach: f64) -> Vec<Tie> {
    let corners = |face: &Face| [0, 1, 2].map(|place| points[face.nodes[place]]);
    let mut found = Vec::new();
    for node in nodes {
        let p = points[*node];
        let mut best: Option<(f64, Face, [f64; 3])> = None;
        for face in faces {
            let l = nearest(p, corners(face));
            let c = corners(face);
            let q = [0, 1, 2].map(|axis| l[0] * c[0][axis] + l[1] * c[1][axis] + l[2] * c[2][axis]);
            let distance = dot(sub(p, q), sub(p, q)).sqrt();
            if distance <= reach && best.is_none_or(|(least, ..)| distance < least) {
                best = Some((distance, *face, l));
            }
        }
        if let Some((_, face, l)) = best {
            let values = shapes([l[0], l[1], l[2], 0.0]);
            let weights = [
                values[0], values[1], values[2], values[4], values[5], values[6],
            ];
            let sum = |axis: usize| {
                let parts = face.nodes.iter().zip(weights);
                parts
                    .map(|(node, weight)| weight * points[*node][axis])
                    .sum::<f64>()
            };
            let way = sub(p, [sum(0), sum(1), sum(2)]);
            found.push(Tie {
                node: *node,
                face: face.nodes,
                weights,
                apex: face.apex,
                lift: lift(corners(&face), points[face.apex], way),
                stiffness: 0.0,
            });
        }
    }
    let total: f64 = faces.iter().map(|face| area(corners(face))).sum();
    let share = total / found.len().max(1) as f64;
    for tie in &mut found {
        tie.stiffness = STIFFNESS * share;
    }
    found
}

/// Entries of the tie springs, each scaled by `scale`.
pub fn tie_entries(base: &Base, ties: &[Tie], scale: f64) -> Result<Vec<Entry>, Finding> {
    let mut entries = Vec::new();
    for tie in ties {
        for axis in 0..3 {
            let node = |node: usize| Dof::Node { node, axis };
            let mut terms = base.terms(node(tie.node))?;
            for (other, weight) in tie.holders() {
                let more = base.terms(node(other))?;
                terms.extend(
                    more.into_iter()
                        .map(|(unknown, factor)| (unknown, -weight * factor)),
                );
            }
            base.form(&mut entries, &terms, TIE * tie.stiffness * scale);
        }
    }
    Ok(entries)
}
