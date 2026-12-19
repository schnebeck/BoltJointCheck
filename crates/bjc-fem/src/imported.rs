// BoltJointCheck - crates/bjc-fem/src/imported.rs
// A mesh read from a Gmsh file instead of the own mesher, for comparisons
// of meshes: volumes tagged 1, 2, ... become the bodies 0, 1, ...; nodes two
// neighbouring bodies share become coincident node pairs of their interface.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::path::PathBuf;

use bjc_core::model::Joint;

use crate::finding::Finding;
use crate::frame::Frame;
use crate::imported_sets::{body_faces, bolt_sets};
use crate::mesh::{BodyMesh, Interface, Mesh, MeshReport, ABSENT};
use crate::msh::{read, MshMesh};
use crate::plan::Plan;

/// Corners of the four faces and the mid-side slots of their edges.
const FACES: [([usize; 3], [usize; 3]); 4] = [
    ([0, 1, 2], [4, 5, 6]),
    ([0, 1, 3], [4, 8, 7]),
    ([1, 2, 3], [5, 9, 8]),
    ([0, 2, 3], [6, 9, 7]),
];
/// Corner pairs of the edges in the order of the mid-side slots 4 to 9 of
/// the kernel.
const EDGES: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 0), (0, 3), (1, 3), (2, 3)];

/// Path of the mesh file that replaces the own mesher, if one is set.
pub fn wanted() -> Option<PathBuf> {
    std::env::var_os("BJC_FEM_MESH")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
}

/// Corner pairs of the edges in the order of the mid-side nodes 4 to 9 of
/// a Gmsh file.
const GMSH_EDGES: [(usize, usize); 6] = [(0, 1), (1, 2), (0, 2), (0, 3), (2, 3), (1, 3)];

/// Element in the order of the kernel with a positive volume.
fn element(nodes: &[usize; 10], place: &dyn Fn(usize) -> [f64; 3]) -> Option<[usize; 10]> {
    let mut corners = [nodes[0], nodes[1], nodes[2], nodes[3]];
    let p = corners.map(place);
    let edge = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|axis| b[axis] - a[axis]);
    let [u, v, w] = [edge(p[0], p[1]), edge(p[0], p[2]), edge(p[0], p[3])];
    let volume = u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0])
        + u[2] * (v[0] * w[1] - v[1] * w[0]);
    if volume == 0.0 || !volume.is_finite() {
        return None;
    }
    let key = |a: usize, b: usize| (a.min(b), a.max(b));
    let mids: HashMap<(usize, usize), usize> = GMSH_EDGES
        .iter()
        .enumerate()
        .map(|(slot, (a, b))| (key(nodes[*a], nodes[*b]), nodes[4 + slot]))
        .collect();
    if volume < 0.0 {
        corners.swap(1, 2);
    }
    let mut result = [0usize; 10];
    result[..4].copy_from_slice(&corners);
    for (slot, (a, b)) in EDGES.iter().enumerate() {
        result[4 + slot] = *mids.get(&key(corners[*a], corners[*b]))?;
    }
    Some(result)
}

/// Numbers the nodes body by body; a node of two bodies gets one number in each.
struct Numbering {
    nodes: Vec<[f64; 3]>,
    own: Vec<HashMap<usize, usize>>,
}

fn number(msh: &MshMesh, bodies: &[Vec<[usize; 10]>]) -> Numbering {
    let mut numbering = Numbering {
        nodes: Vec::new(),
        own: Vec::new(),
    };
    for elements in bodies {
        let mut own = HashMap::new();
        for element in elements {
            for tag in element {
                own.entry(*tag).or_insert_with(|| {
                    numbering.nodes.push(msh.nodes[tag]);
                    numbering.nodes.len() - 1
                });
            }
        }
        numbering.own.push(own);
    }
    numbering
}

/// Interfaces of neighbouring bodies with their faces as plan triangles.
fn interfaces(bodies: &[Vec<[usize; 10]>], numbering: &Numbering, mesh: &mut Mesh) {
    for upper in 1..bodies.len() {
        let lower = upper - 1;
        let shared = |tag: &usize| numbering.own[lower].contains_key(tag);
        let mut interface = Interface {
            lower,
            upper,
            pairs: Vec::new(),
            triangles: Vec::new(),
        };
        let mut points: HashMap<usize, usize> = HashMap::new();
        for element in &bodies[upper] {
            for (corners, mids) in FACES {
                let tags = corners.map(|slot| element[slot]);
                if !tags
                    .iter()
                    .chain(mids.map(|slot| element[slot]).iter())
                    .all(shared)
                {
                    continue;
                }
                let plan = tags.map(|tag| {
                    *points.entry(tag).or_insert_with(|| {
                        let node = numbering.own[upper][&tag];
                        let place = numbering.nodes[node];
                        mesh.plan.points.push([place[0], place[2]]);
                        let point = mesh.plan.points.len() - 1;
                        let corners = &mut mesh.bodies[upper].corners;
                        corners.resize(point + 1, ABSENT);
                        corners[point] = node as u32;
                        point
                    })
                });
                for (slot, (a, b)) in [(0, 1), (1, 2), (2, 0)].iter().enumerate() {
                    let [first, second] =
                        [tags[*a], tags[*b]].map(|tag| numbering.own[upper][&tag]);
                    let mid = numbering.own[upper][&element[mids[slot]]];
                    mesh.mids
                        .insert((first.min(second), first.max(second)), mid);
                }
                interface.triangles.push(mesh.plan.triangles.len());
                mesh.plan.triangles.push(plan);
            }
        }
        for (tag, node) in &numbering.own[upper] {
            if let Some(below) = numbering.own[lower].get(tag) {
                interface.pairs.push([*below, *node]);
            }
        }
        interface.pairs.sort_unstable();
        mesh.interfaces.push(interface);
    }
}

pub fn read_mesh(path: &PathBuf, joint: &Joint) -> Result<Mesh, Finding> {
    let text = std::fs::read_to_string(path).map_err(|_| Finding::Settings)?;
    let msh = read(&text).map_err(|message| {
        crate::trace::line(|| format!("mesh file {}: {message}", path.display()));
        Finding::Settings
    })?;
    from_msh(&msh, joint)
}

/// The kernel's mesh of second order tetrahedra tagged by body: tag 1 is
/// body 0. Tags two bodies share become coincident node pairs.
pub fn from_msh(msh: &MshMesh, joint: &Joint) -> Result<Mesh, Finding> {
    let count = joint.bodies.len();
    let place = |tag: usize| msh.nodes[&tag];
    let mut bodies: Vec<Vec<[usize; 10]>> = vec![Vec::new(); count];
    for (index, (tag, nodes)) in msh.tetrahedra.iter().enumerate() {
        let body = tag
            .checked_sub(1)
            .filter(|body| *body < count)
            .ok_or(Finding::Settings)?;
        bodies[body].push(element(nodes, &place).ok_or(Finding::Inverted { element: index })?);
    }
    let numbering = number(msh, &bodies);
    let mut mesh = Mesh {
        nodes: numbering.nodes.clone(),
        elements: Vec::new(),
        bodies: Vec::new(),
        mids: HashMap::new(),
        plan: Plan {
            points: Vec::new(),
            triangles: Vec::new(),
            members: vec![Vec::new(); count],
            adjoining: vec![Vec::new(); count],
        },
        frame: Frame {
            regions: Vec::new(),
            bolts: Vec::new(),
            welded: 0.0,
            finest: None,
        },
        interfaces: Vec::new(),
        bolts: Vec::new(),
        faces: Vec::new(),
        report: MeshReport::default(),
    };
    for (body, elements) in bodies.iter().enumerate() {
        let first = mesh.elements.len();
        let own = &numbering.own[body];
        mesh.elements
            .extend(elements.iter().map(|element| element.map(|tag| own[&tag])));
        let nodes = own.values().copied();
        let range = nodes.clone().min().unwrap_or(0)..nodes.max().map_or(0, |last| last + 1);
        mesh.bodies.push(BodyMesh {
            levels: vec![0.0],
            corners: Vec::new(),
            piles: Vec::new(),
            nodes: range,
            elements: first..mesh.elements.len(),
            adjoining: None,
        });
    }
    interfaces(&bodies, &numbering, &mut mesh);
    let points = mesh.plan.points.len();
    for body in &mut mesh.bodies {
        body.corners.resize(points, ABSENT);
    }
    mesh.bolts = bolt_sets(&mesh, joint);
    for (bolt, sets) in mesh.bolts.iter().enumerate() {
        let counts = [sets.head.len(), sets.thread.len(), sets.nut.len()];
        crate::trace::line(|| format!("imported bolt {bolt}: head, thread, nut nodes {counts:?}"));
    }
    mesh.faces = body_faces(&mesh, joint);
    mesh.report.nodes = mesh.nodes.len();
    mesh.report.elements = mesh.elements.len();
    mesh.report.plan_triangles = mesh.plan.triangles.len();
    Ok(mesh)
}
