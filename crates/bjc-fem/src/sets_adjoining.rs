// BoltJointCheck - crates/bjc-fem/src/sets_adjoining.rs
// Node sets of an adjoining structure: its free end and its lateral surfaces.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use crate::mesh::Mesh;
use crate::outline::{middle, Point};

/// Plan edge between two plan points, the smaller index first.
type Edge = (usize, usize);

/// Free end, outer and inner lateral surface of a structure.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AdjoiningSets {
    pub end: Vec<usize>,
    pub outer: Vec<usize>,
    pub inner: Vec<usize>,
}

fn sorted(mut nodes: Vec<usize>) -> Vec<usize> {
    nodes.sort_unstable();
    nodes.dedup();
    nodes
}

/// Distance of the point from the nearest edge of the closed polygon.
fn loop_distance(polygon: &[Point], point: Point) -> f64 {
    let count = polygon.len();
    let to_edge = |index: usize| {
        let [a, b] = [polygon[index], polygon[(index + 1) % count]];
        let edge = [b[0] - a[0], b[1] - a[1]];
        let length = edge[0] * edge[0] + edge[1] * edge[1];
        let along = ((point[0] - a[0]) * edge[0] + (point[1] - a[1]) * edge[1]) / length;
        let at = along.clamp(0.0, 1.0);
        (point[0] - a[0] - at * edge[0]).hypot(point[1] - a[1] - at * edge[1])
    };
    (0..count).map(to_edge).fold(f64::MAX, f64::min)
}

/// Plan edges that exactly one triangle of the structure uses.
fn rim(mesh: &Mesh, triangles: &[usize]) -> Vec<(usize, usize)> {
    let mut uses: HashMap<(usize, usize), u8> = HashMap::new();
    for triangle in triangles {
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

/// Nodes of the vertical strip over the plan edges through the levels of
/// the structure.
fn strip(mesh: &Mesh, body: usize, levels: usize, edges: &[(usize, usize)]) -> Vec<usize> {
    let corner = |point: usize, level: usize| mesh.adjoining_corner(body, point, level);
    let mut nodes = Vec::new();
    for (first, second) in edges {
        for level in 0..levels {
            let [Some(a), Some(b)] = [corner(*first, level), corner(*second, level)] else {
                continue;
            };
            nodes.extend([a, b]);
            nodes.extend(mesh.mid(a, b));
            let high = [corner(*first, level + 1), corner(*second, level + 1)];
            if let [Some(above_a), Some(above_b)] = high {
                nodes.extend(mesh.mid(a, above_a));
                nodes.extend(mesh.mid(b, above_b));
                nodes.extend(mesh.mid(a, above_b));
            }
        }
    }
    sorted(nodes)
}

/// The node sets of the structure of the body; empty without one.
pub fn adjoining_sets(mesh: &Mesh, body: usize) -> AdjoiningSets {
    let (Some(part), Some(loops)) = (
        mesh.bodies[body].adjoining.as_ref(),
        mesh.frame.regions[body].adjoining.as_ref(),
    ) else {
        return AdjoiningSets::default();
    };
    let end = part.end();
    let mut faces = Vec::new();
    for triangle in &part.triangles {
        let [a, b, c] = mesh.plan.triangles[*triangle];
        let corners = [a, b, c].map(|point| mesh.adjoining_corner(body, point, end));
        let [Some(a), Some(b), Some(c)] = corners else {
            continue;
        };
        faces.extend([a, b, c]);
        faces.extend(
            [(a, b), (b, c), (c, a)]
                .into_iter()
                .filter_map(|(x, y)| mesh.mid(x, y)),
        );
    }
    let place = |edge: &(usize, usize)| middle(mesh.plan.points[edge.0], mesh.plan.points[edge.1]);
    let inner_side = |edge: &&(usize, usize)| {
        loops.inner.as_ref().is_some_and(|inner| {
            loop_distance(inner, place(edge)) < loop_distance(&loops.outer, place(edge))
        })
    };
    let edges = rim(mesh, &part.triangles);
    let (inner, outer): (Vec<Edge>, Vec<Edge>) = edges.iter().partition(|edge| inner_side(edge));
    let levels = part.levels.len();
    AdjoiningSets {
        end: sorted(faces),
        outer: strip(mesh, body, levels, &outer),
        inner: strip(mesh, body, levels, &inner),
    }
}
