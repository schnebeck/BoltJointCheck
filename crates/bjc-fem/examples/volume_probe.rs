// BoltJointCheck - crates/bjc-fem/examples/volume_probe.rs
// Measures the volume meshes of the free tetrahedral mesher for project files.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: volume_probe <project.bjc>...

use std::collections::HashSet;
use std::path::PathBuf;

use bjc_core::project::Project;
use bjc_fem::tet::{surface, volume, Grade};
use tet_mesher::Shell;

fn edge(a: usize, b: usize) -> [usize; 2] {
    [a.min(b), a.max(b)]
}

fn sorted(mut face: [usize; 3]) -> [usize; 3] {
    face.sort_unstable();
    face
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn triple(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

/// Signed volume of a tetrahedron.
fn tet_volume(points: &[[f64; 3]], tet: &[usize; 4]) -> f64 {
    let [a, b, c, d] = tet.map(|at| points[at]);
    triple(sub(b, a), sub(c, a), sub(d, a)) / 6.0
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Smallest dihedral angle of a tetrahedron, in degrees.
fn dihedral(points: &[[f64; 3]], tet: &[usize; 4]) -> f64 {
    let mut smallest = 180.0f64;
    for a in 0..4 {
        for b in a + 1..4 {
            let rest: Vec<usize> = (0..4).filter(|at| *at != a && *at != b).collect();
            let [p, q] = [tet[a], tet[b]].map(|at| points[at]);
            let [c, d] = [tet[rest[0]], tet[rest[1]]].map(|at| points[at]);
            let axis = sub(q, p);
            let n1 = cross(axis, sub(c, p));
            let n2 = cross(axis, sub(d, p));
            let dot = n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2];
            let norm = |n: [f64; 3]| (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let cosine = (dot / (norm(n1) * norm(n2))).clamp(-1.0, 1.0);
            smallest = smallest.min(cosine.acos().to_degrees());
        }
    }
    smallest
}

/// Volume the shell encloses, by the divergence theorem.
fn shell_volume(points: &[[f64; 3]], shell: &Shell) -> f64 {
    let sum: f64 = shell
        .triangles
        .iter()
        .map(|t| triple(points[t[0]], points[t[1]], points[t[2]]))
        .sum();
    (sum / 6.0).abs()
}

fn main() {
    for path in std::env::args().skip(1) {
        let joint = match Project::load(&PathBuf::from(&path)) {
            Ok(project) => project.joint,
            Err(error) => {
                println!("{path}: does not load: {error:?}");
                continue;
            }
        };
        for (name, grade, segments) in [("coarse", Grade::COARSE, 8), ("fine", Grade::FINE, 16)] {
            let shells = match surface(&joint, grade, segments) {
                Ok(mesh) => mesh,
                Err(finding) => {
                    println!("{path} {name}: surface {finding:?}");
                    continue;
                }
            };
            let mesh = match volume(&shells) {
                Ok(solid) => solid.mesh,
                Err(finding) => {
                    println!("{path} {name}: volume {finding:?}");
                    continue;
                }
            };
            let mut nodes = 0;
            println!(
                "{path} {name}: surface {:.3} s, volume {:.3} s, {} points, {} recovery points in {} rounds",
                shells.seconds,
                mesh.seconds,
                mesh.points.len(),
                mesh.recovered,
                mesh.rounds
            );
            let mut all_nodes = HashSet::new();
            for (block, shell) in mesh.blocks.iter().zip(&mesh.shells) {
                let vertices: HashSet<usize> = block.tets.iter().flatten().copied().collect();
                let mut edges = HashSet::new();
                let mut faces = HashSet::new();
                for tet in &block.tets {
                    for a in 0..4 {
                        for b in a + 1..4 {
                            edges.insert(edge(tet[a], tet[b]));
                        }
                        let rest: Vec<usize> =
                            (0..4).filter(|at| *at != a).map(|at| tet[at]).collect();
                        faces.insert(sorted([rest[0], rest[1], rest[2]]));
                    }
                }
                let missing = shell
                    .triangles
                    .iter()
                    .filter(|t| !faces.contains(&sorted(**t)))
                    .count();
                let volumes: Vec<f64> = block
                    .tets
                    .iter()
                    .map(|t| tet_volume(&mesh.points, t))
                    .collect();
                let inverted = volumes.iter().filter(|v| **v <= 0.0).count();
                let total: f64 = volumes.iter().sum();
                let angles: Vec<f64> = block
                    .tets
                    .iter()
                    .map(|t| dihedral(&mesh.points, t))
                    .collect();
                let worst = angles.iter().copied().fold(180.0, f64::min);
                let slivers = angles.iter().filter(|a| **a < 5.0).count();
                let poor = angles.iter().filter(|a| **a < 10.0).count();
                let enclosed = shell_volume(&mesh.points, shell);
                nodes += vertices.len() + edges.len();
                all_nodes.extend(vertices.iter().copied());
                all_nodes.extend(edges.iter().map(|e| usize::MAX - e[0] * 1_000_000 - e[1]));
                println!(
                    "  {:?}: {} vertices, {} tets, {} edges, tet10 nodes {}, missing triangles {} of {}, inverted {}, volume {:.6e} / shell {:.6e} ({:+.2e}), dihedral min {:.2} deg, below 5 deg {}, below 10 deg {}",
                    block.part,
                    vertices.len(),
                    block.tets.len(),
                    edges.len(),
                    vertices.len() + edges.len(),
                    missing,
                    shell.triangles.len(),
                    inverted,
                    total,
                    enclosed,
                    total / enclosed - 1.0,
                    worst,
                    slivers,
                    poor
                );
            }
            println!(
                "  tet10 nodes, parts counted apart: {nodes}, shared nodes merged: {}",
                all_nodes.len()
            );
        }
    }
}
