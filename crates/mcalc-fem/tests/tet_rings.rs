// MCalc - crates/mcalc-fem/tests/tet_rings.rs
// Head and thread couplings of countersunk screws cover their whole faces in the free mesh.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The joint is the sample `countersunk-cover`: screws in countersinks of a
//! cover on a tapped base plate. The free mesher divides a hole by its size
//! field and the frame by its own rule, so the corners of the two polygons
//! lie at different distances from the axis. The rows at the edges of the
//! bearing ring, at the end of the engaged thread and the fit to the cone
//! follow the hole of the free mesher on every level. The faces of the head
//! coupling then cover the cone between the edges of the bearing ring,
//! whose area is the projected area over sin(alpha / 2), and the faces of
//! the thread coupling the hole wall over the engaged length.

use std::collections::HashMap;
use std::path::PathBuf;

use mcalc_core::fem::MeshLevel;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::bolt_sets::engagement;
use mcalc_fem::tet::build::tet_mesh;
use mcalc_fem::Mesh;

/// Corners of the four faces of a tetrahedron.
const FACES: [[usize; 3]; 4] = [[0, 1, 2], [0, 1, 3], [1, 2, 3], [0, 2, 3]];

/// Area of the shell faces whose corners all lie in the set.
fn covered(mesh: &Mesh, set: &[usize]) -> f64 {
    let mut count: HashMap<[usize; 3], usize> = HashMap::new();
    for element in &mesh.elements {
        for face in FACES {
            let mut key = face.map(|corner| element[corner]);
            key.sort_unstable();
            *count.entry(key).or_default() += 1;
        }
    }
    let mut area = 0.0;
    for (face, seen) in count {
        if seen != 1 || !face.iter().all(|node| set.binary_search(node).is_ok()) {
            continue;
        }
        let [a, b, c] = face.map(|node| mesh.nodes[node]);
        let u = [0, 1, 2].map(|axis| b[axis] - a[axis]);
        let v = [0, 1, 2].map(|axis| c[axis] - a[axis]);
        let normal = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        area += 0.5 * normal.iter().map(|part| part * part).sum::<f64>().sqrt();
    }
    area
}

fn sample() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("countersunk-cover.mcalc")).expect("sample");
    project.joint
}

/// Largest distance of the coupled nodes from the axis of the bolt: the
/// corners of the hole polygon of the free mesher.
fn reach(mesh: &Mesh, set: &[usize], center: [f64; 2]) -> f64 {
    set.iter()
        .map(|node| {
            let [x, _, z] = mesh.nodes[*node];
            (x - center[0]).hypot(z - center[1])
        })
        .fold(0.0, f64::max)
}

#[test]
fn the_thread_coupling_covers_the_engaged_length_on_both_levels() {
    let joint = sample();
    let depth = engagement(&joint, 0);
    for level in [MeshLevel::Coarse, MeshLevel::Fine] {
        let mut joint = joint.clone();
        joint.fem.mesh = level;
        let mesh = tet_mesh(&joint).expect("tet mesh");
        for (bolt, sets) in mesh.bolts.iter().enumerate() {
            let place = &joint.bolts()[bolt];
            let mut thread = sets.thread.clone();
            thread.sort_unstable();
            let corner = reach(&mesh, &thread, [place.x, place.z]);
            // The wall of a polygon is at most its corner circle long.
            let exact = std::f64::consts::TAU * corner * depth;
            let found = covered(&mesh, &thread);
            let off = (found - exact) / exact;
            println!("{level:?} bolt {bolt}: thread wall {found:.1} mm^2, corner circle {exact:.1} mm^2, {off:+.3}");
            assert!(
                off < 1e-6 && off > -0.05,
                "{level:?} bolt {bolt}: thread wall off by {off}"
            );
        }
    }
}

#[test]
fn the_head_bears_on_the_whole_cone_ring_on_both_levels() {
    let sample = sample();
    let cone = sample.fasteners[0].cone().expect("cone");
    let half = 0.5 * sample.fasteners[0].countersunk.expect("countersink").angle;
    let exact = cone.projected_area() / half.to_radians().sin();
    for level in [MeshLevel::Coarse, MeshLevel::Fine] {
        let mut joint = sample.clone();
        joint.fem.mesh = level;
        let mesh = tet_mesh(&joint).expect("tet mesh");
        for (bolt, sets) in mesh.bolts.iter().enumerate() {
            let mut head = sets.head.clone();
            head.sort_unstable();
            let found = covered(&mesh, &head);
            let off = (found - exact) / exact;
            println!("{level:?} bolt {bolt}: head ring {found:.1} mm^2, exact {exact:.1} mm^2, {off:+.3}");
            assert!(
                off.abs() < 0.05,
                "{level:?} bolt {bolt}: head ring off by {off}"
            );
        }
    }
}
