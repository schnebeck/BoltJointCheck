// MCalc - crates/mcalc-fem/tests/tet_cone.rs
// Countersinks in the free tetrahedral mesher against the extruding mesher.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The joint is the sample `countersunk-cover`: four screws ISO 10642 -
//! M10 x 30 - 10.9 in countersinks of a cover 15 mm thick on a tapped base
//! plate. Both meshers fit the mesh to the cone. The extruding mesher
//! needs its fine level here: its parts come out 27 % softer there than on
//! the coarse level. The free mesh on the coarse level meets the extruding
//! one on the fine level in delta_P within 3 % and in F_SA within 7 % of
//! the largest F_SA of the joint, which is about 30 N under a load of
//! 6325 N. A ring groove in the interface meshes together with the cones.

use std::path::PathBuf;
use std::time::Instant;

use mcalc_core::fem::MeshLevel;
use mcalc_core::geometry::stack_layers;
use mcalc_core::groove::Groove;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::check_measure::expected_volume;
use mcalc_fem::check_topology::corners;
use mcalc_fem::tet::build::tet_mesh;
use mcalc_fem::{analyse, mesh_joint, Analysis, Mesh, MeshSettings, Options};
use tet_mesher::shape::{smallest_dihedral, volume6};

fn sample() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("countersunk-cover.mcalc")).expect("sample");
    project.joint
}

/// The analysis of the joint on the given mesh.
fn run(name: &str, mesh: Mesh, joint: &Joint) -> Analysis {
    let options = Options {
        mesh: Some(mesh),
        ..Options::default()
    };
    let start = Instant::now();
    let found = analyse(joint, &options).unwrap_or_else(|f| panic!("{name}: {f:?}"));
    let added: Vec<String> = found
        .bolts
        .iter()
        .map(|bolt| format!("{:.1}", bolt.added))
        .collect();
    println!(
        "{name}: {} nodes, {:.2} s, F_SA {} N, delta_P {:.4e} mm/N",
        found.sizes.nodes,
        start.elapsed().as_secs_f64(),
        added.join(" "),
        found.types[0].parts_model,
    );
    found
}

/// Relative difference of two values; F_SA, which is small at some bolts,
/// counts against the largest F_SA of the joint.
fn apart(one: f64, two: f64) -> f64 {
    (one - two).abs() / two.abs()
}

/// Edges of the quadratic tetrahedron in the order of its mid-side nodes.
const EDGES: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 0), (0, 3), (1, 3), (2, 3)];

/// Determinant of the Jacobian of the quadratic tetrahedron at the volume
/// coordinates `at`.
fn jacobian(p: [[f64; 3]; 10], at: [f64; 4]) -> f64 {
    let mut along = [[0.0; 3]; 4];
    for (k, slope) in along.iter_mut().enumerate() {
        for axis in 0..3 {
            let mut sum = p[k][axis] * (4.0 * at[k] - 1.0);
            for (mid, (a, b)) in EDGES.iter().enumerate() {
                if *a == k {
                    sum += p[4 + mid][axis] * 4.0 * at[*b];
                }
                if *b == k {
                    sum += p[4 + mid][axis] * 4.0 * at[*a];
                }
            }
            slope[axis] = sum;
        }
    }
    let column = |k: usize| [0, 1, 2].map(|axis| along[k][axis] - along[0][axis]);
    let [u, v, w] = [column(1), column(2), column(3)];
    u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0])
        + u[2] * (v[0] * w[1] - v[1] * w[0])
}

/// Checks the mesh: every body within 1 % of its exact volume with the
/// cones, a positive Jacobian at the corners and the centre of every
/// element. Returns the smallest dihedral angle in degrees of the
/// elements around the cones.
fn checked(name: &str, mesh: &Mesh, joint: &Joint) -> f64 {
    for body in 0..mesh.bodies.len() {
        let elements = mesh.bodies[body].elements.clone();
        let found: f64 = elements
            .map(|element| volume6(corners(mesh, element)) / 6.0)
            .sum();
        let exact = expected_volume(mesh, joint, body, false);
        let off = (found - exact) / exact;
        println!("{name}: body {body} volume {found:.1} mm^3, exact {exact:.1} mm^3, {off:+.2e}");
        assert!(off.abs() < 0.01, "{name}: body {body} volume off by {off}");
    }
    let mut points = vec![[0.25; 4]];
    points.extend((0..4).map(|k| [0, 1, 2, 3].map(|at| if at == k { 1.0 } else { 0.0 })));
    let top = stack_layers(joint).last().expect("bodies")[1];
    let mut least = f64::MAX;
    for (index, element) in mesh.elements.iter().enumerate() {
        let p = element.map(|node| mesh.nodes[node]);
        for at in &points {
            let value = jacobian(p, *at);
            assert!(value > 0.0, "{name}: element {index} Jacobian {value}");
        }
        let corners = [p[0], p[1], p[2], p[3]];
        let near = joint.bolts().iter().any(|bolt| {
            let cone = joint.fasteners[bolt.fastener].cone().expect("cone");
            let [x, y, z] = corners[0];
            (x - bolt.x).hypot(z - bolt.z) < cone.zone() && y > top - cone.depth() - 1.0
        });
        if near {
            least = least.min(smallest_dihedral(corners));
        }
    }
    println!("{name}: smallest dihedral angle around the cones {least:.2} degrees");
    least
}

#[test]
fn the_free_mesher_meshes_the_cone_like_the_extruding_one() {
    let joint = sample();
    let mesh = tet_mesh(&joint).expect("tet mesh");
    println!(
        "tet mesh: {} nodes, {:.2} s",
        mesh.nodes.len(),
        mesh.report.seconds
    );
    assert!(checked("countersunk", &mesh, &joint) > 0.0);
    let cone = joint.fasteners[0].cone().expect("cone");
    let [outer, inner] = cone.bearing_depths();
    let bolt = &joint.bolts()[0];
    assert!(!mesh.bolts[0].head.is_empty());
    for node in &mesh.bolts[0].head {
        let [x, y, z] = mesh.nodes[*node];
        let depth = 15.0 - y;
        let within = depth > outer - 1e-6 && depth < inner + 1e-6;
        assert!(within, "depth {depth}");
        let radius = (x - bolt.x).hypot(z - bolt.z);
        let wall = cone.radius_at(depth);
        assert!((radius - wall).abs() < 0.1 * wall, "radius {radius}");
    }
    let free = run("tet coarse", mesh, &joint);
    let mut fine = joint.clone();
    fine.fem.mesh = MeshLevel::Fine;
    let extruded = mesh_joint(&fine, &MeshSettings::fine(&fine)).expect("extruded mesh");
    let layered = run("extrude fine", extruded, &fine);
    let largest = layered
        .bolts
        .iter()
        .map(|bolt| bolt.added.abs())
        .fold(0.0, f64::max);
    for (one, two) in free.bolts.iter().zip(&layered.bolts) {
        let share = (one.added - two.added).abs() / largest;
        let name = &one.name;
        assert!(share < 0.1, "{name}: F_SA off by {share} of the largest");
    }
    let ratio = apart(free.types[0].parts_model, layered.types[0].parts_model);
    assert!(ratio < 0.05, "delta_P off by {ratio}");
    let mut grooved = joint.clone();
    grooved.bodies[0].groove = Some(Groove {
        diameter: 60.0,
        width: 4.0,
        depth: 2.5,
        force: 0.0,
        ring: None,
    });
    let mesh = tet_mesh(&grooved).expect("countersinks with a ring groove");
    assert!(checked("with groove", &mesh, &grooved) > 0.0);
}
