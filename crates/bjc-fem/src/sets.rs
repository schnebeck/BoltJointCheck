// BoltJointCheck - crates/bjc-fem/src/sets.rs
// Node sets of the mesh: interfaces, bearing rings, hole walls and free faces.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use bjc_core::model::Joint;

use crate::bolt_sets::bolt_sets;
use crate::mesh::{BodyFaces, Interface, Mesh};
use crate::outline::{distance, middle};
use crate::sets_adjoining::adjoining_sets;

fn sorted(mut nodes: Vec<usize>) -> Vec<usize> {
    nodes.sort_unstable();
    nodes.dedup();
    nodes
}

/// Plan edges that exactly one triangle of the body uses, ascending.
pub fn boundary_edges(mesh: &Mesh, body: usize) -> Vec<(usize, usize)> {
    let mut uses: HashMap<(usize, usize), u8> = HashMap::new();
    for triangle in &mesh.plan.members[body] {
        let [a, b, c] = mesh.plan.triangles[*triangle];
        for (first, second) in [(a, b), (b, c), (c, a)] {
            *uses
                .entry((first.min(second), first.max(second)))
                .or_insert(0) += 1;
        }
    }
    let mut edges: Vec<(usize, usize)> = uses
        .into_iter()
        .filter(|(_, count)| *count == 1)
        .map(|(edge, _)| edge)
        .collect();
    edges.sort_unstable();
    edges
}

/// Nodes of the vertical strip over the plan edges through all levels of
/// the body, as far as the body has nodes there.
pub(crate) fn strip(mesh: &Mesh, body: usize, edges: &[(usize, usize)]) -> Vec<usize> {
    let levels = mesh.bodies[body].levels.len();
    let mut nodes = Vec::new();
    for (first, second) in edges {
        for level in 0..levels {
            let low = [
                mesh.corner(body, *first, level),
                mesh.corner(body, *second, level),
            ];
            let [Some(a), Some(b)] = low else {
                continue;
            };
            nodes.extend([a, b]);
            nodes.extend(mesh.mid(a, b));
            let high = [
                mesh.corner(body, *first, level + 1),
                mesh.corner(body, *second, level + 1),
            ];
            if let [Some(above_a), Some(above_b)] = high {
                nodes.extend(mesh.mid(a, above_a));
                nodes.extend(mesh.mid(b, above_b));
                nodes.extend(mesh.mid(a, above_b));
            }
        }
    }
    sorted(nodes)
}

/// Nodes of the plan triangles at the level `level_of` gives for each.
pub(crate) fn sheet(
    mesh: &Mesh,
    body: usize,
    triangles: &[usize],
    level_of: impl Fn(usize) -> usize,
) -> Vec<usize> {
    let faces = triangles
        .iter()
        .filter_map(|triangle| mesh.face(body, *triangle, level_of(*triangle)));
    sorted(faces.flatten().collect())
}

fn interfaces(mesh: &Mesh) -> Vec<Interface> {
    let mut found = Vec::new();
    for lower in 0..mesh.bodies.len().saturating_sub(1) {
        let upper = lower + 1;
        let top = mesh.bodies[lower].levels.len() - 1;
        let shared = |triangle: &usize| {
            mesh.pile(lower, *triangle) == top && mesh.pile(upper, *triangle) > 0
        };
        let triangles: Vec<usize> = mesh.plan.members[lower]
            .iter()
            .copied()
            .filter(shared)
            .collect();
        let mut pairs = Vec::new();
        for triangle in &triangles {
            let below = mesh.face(lower, *triangle, top);
            let above = mesh.face(upper, *triangle, 0);
            if let (Some(below), Some(above)) = (below, above) {
                pairs.extend((0..6).map(|index| [below[index], above[index]]));
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        found.push(Interface {
            lower,
            upper,
            pairs,
            triangles,
        });
    }
    found
}

fn body_faces(mesh: &Mesh, body: usize, edges: &[(usize, usize)]) -> BodyFaces {
    let region = &mesh.frame.regions[body];
    let place = |edge: &(usize, usize)| middle(mesh.plan.points[edge.0], mesh.plan.points[edge.1]);
    let at_hole = |edge: &(usize, usize)| {
        let close = |bolt: &usize| {
            let hole = &mesh.frame.bolts[*bolt].hole;
            distance(place(edge), hole.center) <= hole.reach * (1.0 + 1e-6)
        };
        region.bolts.iter().any(close)
    };
    let at_bore = |edge: &(usize, usize)| {
        let close = |bore: &crate::outline::Ring| {
            distance(place(edge), bore.center) <= bore.reach * (1.0 + 1e-6)
        };
        region.bore.as_ref().is_some_and(close)
    };
    let free: Vec<(usize, usize)> = edges
        .iter()
        .filter(|edge| !at_hole(edge))
        .copied()
        .collect();
    let bore: Vec<(usize, usize)> = free.iter().filter(|edge| at_bore(edge)).copied().collect();
    let outer: Vec<(usize, usize)> = free.iter().filter(|edge| !at_bore(edge)).copied().collect();
    // The face a structure stands on is free outside the structure only.
    let part = mesh.bodies[body].adjoining.as_ref();
    let free = |below: bool| -> Vec<usize> {
        let covered = |triangle: &usize| {
            part.is_some_and(|part| {
                part.below == below && part.triangles.binary_search(triangle).is_ok()
            })
        };
        let members = mesh.plan.members[body].iter();
        members
            .filter(|triangle| !covered(triangle))
            .copied()
            .collect()
    };
    let structure = adjoining_sets(mesh, body);
    BodyFaces {
        bottom: sheet(mesh, body, &free(true), |_| 0),
        top: sheet(mesh, body, &free(false), |triangle| {
            mesh.pile(body, triangle)
        }),
        outer: strip(mesh, body, &outer),
        bore: strip(mesh, body, &bore),
        end: structure.end,
        adjoining_outer: structure.outer,
        adjoining_inner: structure.inner,
    }
}

/// Fills the node sets of a mesh whose nodes and elements stand.
pub fn attach(mesh: &mut Mesh, joint: &Joint) {
    let edges: Vec<Vec<(usize, usize)>> = (0..mesh.bodies.len())
        .map(|body| boundary_edges(mesh, body))
        .collect();
    mesh.interfaces = interfaces(mesh);
    mesh.bolts = bolt_sets(mesh, joint, &edges);
    mesh.faces = (0..mesh.bodies.len())
        .map(|body| body_faces(mesh, body, &edges[body]))
        .collect();
}
