// BoltJointCheck - crates/bjc-fem/src/check_topology.rs
// Mesh check, part one: element orientation, closed surfaces and hole count.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use crate::extrude::volume6;
use crate::finding::Finding;
use crate::mesh::Mesh;

pub fn corners(mesh: &Mesh, element: usize) -> [[f64; 3]; 4] {
    let nodes = mesh.elements[element];
    [nodes[0], nodes[1], nodes[2], nodes[3]].map(|node| mesh.nodes[node])
}

/// Every element has a positive volume, measured against the cube of its
/// longest edge so that the bound does not depend on the unit.
pub fn orientation(mesh: &Mesh) -> Result<(), Finding> {
    for element in 0..mesh.elements.len() {
        let points = corners(mesh, element);
        let longest = crate::check_measure::longest_edge(points);
        let volume = volume6(points);
        if !volume.is_finite() || volume <= 1e-12 * longest.powi(3) {
            return Err(Finding::Inverted { element });
        }
    }
    Ok(())
}

fn key(mut nodes: [usize; 3]) -> [usize; 3] {
    nodes.sort_unstable();
    nodes
}

/// Every face of a body belongs to one or two elements, and the faces with
/// one element form a closed surface: each of their edges joins exactly two
/// of them. A crack inside the body or a missing element breaks this.
pub fn surface(mesh: &Mesh, body: usize) -> Result<(), Finding> {
    let open = Finding::OpenSurface { body };
    let mut uses: HashMap<[usize; 3], u8> = HashMap::new();
    for element in mesh.bodies[body].elements.clone() {
        let [a, b, c, d] = [0, 1, 2, 3].map(|corner| mesh.elements[element][corner]);
        for face in [[a, b, c], [a, b, d], [b, c, d], [a, c, d]] {
            let count = uses.entry(key(face)).or_insert(0);
            *count += 1;
            if *count > 2 {
                return Err(open);
            }
        }
    }
    let mut rims: HashMap<(usize, usize), u8> = HashMap::new();
    for (face, _) in uses.iter().filter(|(_, count)| **count == 1) {
        for (first, second) in [(face[0], face[1]), (face[1], face[2]), (face[0], face[2])] {
            *rims.entry((first, second)).or_insert(0) += 1;
        }
    }
    if rims.values().all(|count| *count == 2) {
        Ok(())
    } else {
        Err(open)
    }
}

fn root(parents: &mut [usize], mut index: usize) -> usize {
    while parents[index] != index {
        parents[index] = parents[parents[index]];
        index = parents[index];
    }
    index
}

/// Number of holes in the plan of a body by Euler's formula: parts minus
/// points plus edges minus triangles.
pub fn holes_found(mesh: &Mesh, body: usize) -> usize {
    holes_among(mesh, &mesh.plan.members[body])
}

fn holes_among(mesh: &Mesh, members: &[usize]) -> usize {
    let mut parents: Vec<usize> = (0..mesh.plan.points.len()).collect();
    let mut used = vec![false; mesh.plan.points.len()];
    let mut edges: HashMap<(usize, usize), ()> = HashMap::new();
    for triangle in members {
        let [a, b, c] = mesh.plan.triangles[*triangle];
        for (first, second) in [(a, b), (b, c), (c, a)] {
            edges.insert((first.min(second), first.max(second)), ());
            let [first_root, second_root] = [root(&mut parents, first), root(&mut parents, second)];
            parents[first_root] = second_root;
            used[first] = true;
        }
    }
    let points: Vec<usize> = (0..used.len()).filter(|point| used[*point]).collect();
    let parts = points
        .iter()
        .filter(|point| parents[**point] == **point)
        .count();
    (parts + edges.len()).saturating_sub(points.len() + members.len())
}

/// The plan of a body holds one hole per bolt and one for the bore of a ring.
/// The plan of its adjoining structure holds one hole when it is hollow and
/// none otherwise: it covers no bolt hole.
pub fn holes(mesh: &Mesh, body: usize) -> Result<(), Finding> {
    let region = &mesh.frame.regions[body];
    let expected = region.bolts.len() + usize::from(region.bore.is_some());
    let found = holes_found(mesh, body);
    let refused = |expected: usize, found: usize| Finding::HoleCount {
        body,
        expected,
        found,
    };
    if found != expected {
        return Err(refused(expected, found));
    }
    if let Some(part) = &region.adjoining {
        let expected = usize::from(part.inner.is_some());
        let found = holes_among(mesh, &mesh.plan.adjoining[body]);
        if found != expected {
            return Err(refused(expected, found));
        }
    }
    Ok(())
}
