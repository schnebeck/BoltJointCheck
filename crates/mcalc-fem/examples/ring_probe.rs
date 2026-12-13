// MCalc - crates/mcalc-fem/examples/ring_probe.rs
// Compares the bolt node sets and the body volumes of the extruding and
// the tetrahedral mesher.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: ring_probe <project.mcalc>
//! Prints per mesher and level the plan radii of the head and nut sets of
//! the first bolt, the area of the faces they cover and the volume of
//! every body.

use std::collections::HashSet;
use std::path::PathBuf;

use mcalc_core::fem::MeshLevel;
use mcalc_core::project::Project;
use mcalc_fem::mesh::Mesh;
use mcalc_fem::tet::build::tet_mesh;
use mcalc_fem::{mesh_joint, MeshSettings};

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(u: [f64; 3], v: [f64; 3]) -> [f64; 3] {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

fn dot(u: [f64; 3], v: [f64; 3]) -> f64 {
    u[0] * v[0] + u[1] * v[1] + u[2] * v[2]
}

fn volume(mesh: &Mesh, body: usize) -> f64 {
    let mut sum = 0.0;
    for element in &mesh.elements[mesh.bodies[body].elements.clone()] {
        let [a, b, c, d] = [0, 1, 2, 3].map(|slot| mesh.nodes[element[slot]]);
        sum += dot(sub(b, a), cross(sub(c, a), sub(d, a))).abs() / 6.0;
    }
    sum
}

/// Radii range of the corner nodes and area of the element faces whose
/// three corners lie in the set.
fn set_shape(mesh: &Mesh, set: &[usize], center: [f64; 2]) -> (f64, f64, f64, usize) {
    let inside: HashSet<usize> = set.iter().copied().collect();
    let radius = |node: usize| {
        let p = mesh.nodes[node];
        (p[0] - center[0]).hypot(p[2] - center[1])
    };
    let mut low = f64::MAX;
    let mut high = 0.0f64;
    for node in set {
        low = low.min(radius(*node));
        high = high.max(radius(*node));
    }
    let mut seen = HashSet::new();
    let mut area = 0.0;
    for element in &mesh.elements {
        for face in [[0, 1, 2], [0, 1, 3], [1, 2, 3], [0, 2, 3]] {
            let nodes = face.map(|slot| element[slot]);
            if !nodes.iter().all(|node| inside.contains(node)) {
                continue;
            }
            let mut key = nodes;
            key.sort_unstable();
            if seen.insert(key) {
                let [a, b, c] = nodes.map(|node| mesh.nodes[node]);
                let n = cross(sub(b, a), sub(c, a));
                area += dot(n, n).sqrt() / 2.0;
            }
        }
    }
    (low, high, area, set.len())
}

fn report(name: &str, mesh: &Mesh, center: [f64; 2]) {
    println!("{name}: {} nodes", mesh.nodes.len());
    let sets = &mesh.bolts[0];
    for (label, set) in [
        ("head", &sets.head),
        ("nut", &sets.nut),
        ("thread", &sets.thread),
    ] {
        if set.is_empty() {
            continue;
        }
        let (low, high, area, count) = set_shape(mesh, set, center);
        println!("  {label}: {count} nodes, radius {low:.3}..{high:.3}, face area {area:.2}");
    }
    for body in 0..mesh.bodies.len() {
        println!("  body {body}: volume {:.1}", volume(mesh, body));
    }
    let nodes_of = |body: usize| -> HashSet<usize> {
        let range = mesh.bodies[body].elements.clone();
        mesh.elements[range].iter().flatten().copied().collect()
    };
    let shared = nodes_of(0).intersection(&nodes_of(1)).count();
    let pairs: Vec<usize> = mesh
        .interfaces
        .iter()
        .map(|side| side.pairs.len())
        .collect();
    let faces = [mesh.faces[0].top.len(), mesh.faces[1].bottom.len()];
    println!("  shared nodes {shared}, pairs {pairs:?}, top of 0 and bottom of 1 {faces:?}");
}

fn main() {
    let path = std::env::args().nth(1).expect("project file");
    let project = Project::load(&PathBuf::from(&path)).expect("loads");
    let mut joint = project.joint;
    let bolt = joint.bolts()[0].clone();
    let center = [bolt.x, bolt.z];
    let kind = &joint.fasteners[bolt.fastener];
    let ring = |d: f64| std::f64::consts::PI * d * d / 4.0;
    println!(
        "bolt 0 at {center:?}: head annulus {:.2}, nut annulus {:.2}",
        ring(kind.head_diameter) - ring(kind.hole_diameter),
        ring(kind.nut.bearing_diameter) - ring(kind.hole_diameter)
    );
    for level in [MeshLevel::Coarse, MeshLevel::Fine] {
        joint.fem.mesh = level;
        let settings = match level {
            MeshLevel::Coarse => MeshSettings::coarse(&joint),
            _ => MeshSettings::fine(&joint),
        };
        match mesh_joint(&joint, &settings) {
            Ok(mesh) => report(&format!("extruded {level:?}"), &mesh, center),
            Err(finding) => println!("extruded {level:?}: {finding:?}"),
        }
        match tet_mesh(&joint) {
            Ok(mesh) => report(&format!("tet {level:?}"), &mesh, center),
            Err(finding) => println!("tet {level:?}: {finding:?}"),
        }
    }
}
