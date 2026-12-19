// BoltJointCheck - crates/bjc-fem/src/free_hold.rs
// Statically determinate hold of a joint at three nodes of its lowest face.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Six motions of single nodes stop the rigid motion of a joint and
//! nothing else: node a keeps its place, node b, the farthest from a,
//! moves only along the line from a to b, and node c, the farthest from
//! that line, keeps its height. Under loads that are in equilibrium by
//! themselves, as the preloads of all bolts are, these supports carry no
//! force, and the joint deforms as if it were free. The three nodes lie on
//! the lowest face of the stack of bodies and belong to no coupling; the
//! most distant ones lie far from the bolts.

use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;
use fem_contact::{Dof, Model};

use crate::finding::Finding;
use crate::mesh::Mesh;

/// Share of the largest distance below which three nodes count as on one
/// line.
const STRAIGHT: f64 = 1e-6;

fn apart(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
}

fn length(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let size = length(v);
    [v[0] / size, v[1] / size, v[2] / size]
}

/// Holds the joint at three nodes of its lowest face that no coupling has
/// `taken`.
pub fn determinate(
    model: &mut Model,
    mesh: &Mesh,
    joint: &Joint,
    taken: &[bool],
) -> Result<(), Finding> {
    let layers = stack_layers(joint);
    let (Some(first), Some(last)) = (layers.first(), layers.last()) else {
        return Err(Finding::Setup);
    };
    let lowest = first[0];
    let level = 1e-9 * (last[1] - lowest).abs().max(1.0);
    let face: Vec<usize> = (0..mesh.nodes.len())
        .filter(|node| !taken[*node] && (mesh.nodes[*node][1] - lowest).abs() <= level)
        .collect();
    let at = |node: usize| mesh.nodes[node];
    let farthest = |from: &dyn Fn(usize) -> f64| {
        face.iter()
            .copied()
            .max_by(|p, q| from(*p).total_cmp(&from(*q)))
    };
    let first = *face.first().ok_or(Finding::Setup)?;
    let a = farthest(&|node| length(apart(at(first), at(node)))).ok_or(Finding::Setup)?;
    let b = farthest(&|node| length(apart(at(a), at(node)))).ok_or(Finding::Setup)?;
    let along = unit(apart(at(a), at(b)));
    let off = |node: usize| length(cross(along, apart(at(a), at(node))));
    let c = farthest(&off).ok_or(Finding::Setup)?;
    if off(c) <= STRAIGHT * length(apart(at(a), at(b))) {
        return Err(Finding::Setup);
    }
    for axis in 0..3 {
        model.supports.push((Dof::Node { node: a, axis }, 0.0));
    }
    // b moves along the line from a only: its local axes are that line,
    // the height and the direction across both.
    let across = cross(along, [0.0, 1.0, 0.0]);
    model
        .frames
        .push((b, [along, [0.0, 1.0, 0.0], unit(across)]));
    for axis in [1, 2] {
        model.supports.push((Dof::Local { node: b, axis }, 0.0));
    }
    model.supports.push((Dof::Node { node: c, axis: 1 }, 0.0));
    Ok(())
}
