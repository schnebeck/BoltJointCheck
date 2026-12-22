// BoltJointCheck - crates/bjc-fem/tests/mesh_faces.rs
// Held, loaded and bearing faces of the free mesh have the area of the input.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;
use std::path::Path;

use bjc_core::model::{Joint, ShapeKind};
use bjc_core::project::Project;
use bjc_fem::solid_tie::faces_in;
use bjc_fem::tet::build::tet_mesh;
use bjc_fem::Mesh;

fn sample(name: &str) -> Joint {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    Project::load(&root.join(format!("samples/{name}.bjc")))
        .expect("sample")
        .joint
}

fn mesh(joint: &Joint) -> Mesh {
    tet_mesh(joint).unwrap_or_else(|finding| panic!("{finding:?}"))
}

fn assert_near(found: f64, expected: f64, share: f64, what: &str) {
    let off = (found / expected - 1.0).abs();
    assert!(off <= share, "{what}: {found:.1} of {expected:.1}");
}

/// Area of the faces of the body whose nodes all lie in `set`.
fn area(mesh: &Mesh, body: usize, set: &[usize], plan: bool) -> f64 {
    let elements = &mesh.elements[mesh.bodies[body].elements.clone()];
    let faces = faces_in(elements, set, mesh.nodes.len());
    let one = |nodes: [usize; 6]| {
        let [a, b, c] = [nodes[0], nodes[1], nodes[2]].map(|node| mesh.nodes[node]);
        let u: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
        let v: [f64; 3] = std::array::from_fn(|axis| c[axis] - a[axis]);
        let normal = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let sum: f64 = normal.iter().map(|part| part * part).sum();
        0.5 * if plan { normal[1].abs() } else { sum.sqrt() }
    };
    faces.iter().map(|face| one(face.nodes)).sum()
}

/// A side that runs close to one of the lower plate still belongs to the
/// outer face, and a side that moved is reported.
#[test]
fn a_plate_beside_another_keeps_its_sides() {
    for (width, x) in [(112.0, 0.0), (116.0, -2.0), (117.0, 1.5), (119.8, 0.0)] {
        let mut joint = sample("bolt-pattern");
        joint.bodies[1].size_a = width;
        joint.bodies[1].x = x;
        let mesh = mesh(&joint);
        let body = &joint.bodies[1];
        let around = 2.0 * (width + body.size_b);
        let found = area(&mesh, 1, &mesh.faces[1].outer, false);
        assert_near(found, around * body.thickness, 0.05, "outer face");
        assert_eq!(mesh.report.welded, mesh.frame.welded);
        let moved = (120.0 - width) / 2.0 + x.abs();
        assert!(mesh.report.welded <= moved + 1e-9);
    }
}

/// Holes next to the rim of a disc are no part of its outer face.
#[test]
fn a_hole_near_the_rim_stays_out_of_the_outer_face() {
    let mut joint = sample("bolt-pattern");
    let (diameter, radius) = (500.0, 237.0);
    for body in &mut joint.bodies {
        body.shape = ShapeKind::Disc;
        body.size_a = diameter;
        body.size_b = 0.0;
    }
    let base = joint.patterns[0].clone();
    let places = [[radius, 0.0], [-radius, 0.0], [0.0, radius], [0.0, -radius]];
    joint.patterns = places
        .iter()
        .enumerate()
        .map(|(index, [x, z])| {
            let mut pattern = base.clone();
            pattern.name = format!("S{}", index + 1);
            pattern.x = *x;
            pattern.z = *z;
            pattern
        })
        .collect();
    let mesh = mesh(&joint);
    for (index, body) in joint.bodies.iter().enumerate() {
        let found = area(&mesh, index, &mesh.faces[index].outer, false);
        assert_near(found, PI * diameter * body.thickness, 0.01, "rim");
    }
}

/// The two walls of a thin tube are two faces.
#[test]
fn a_thin_tube_has_two_walls() {
    let mut joint = sample("flange-circle");
    for part in joint
        .bodies
        .iter_mut()
        .filter_map(|body| body.adjoining.as_mut())
    {
        part.wall = Some(3.2);
    }
    let mesh = mesh(&joint);
    for (index, body) in joint.bodies.iter().enumerate() {
        let Some(part) = body.adjoining else {
            continue;
        };
        let faces = &mesh.faces[index];
        let outer = area(&mesh, index, &faces.adjoining_outer, false);
        assert_near(outer, PI * part.size_a * part.height, 0.02, "outer wall");
        let inner = area(&mesh, index, &faces.adjoining_inner, false);
        let bore = part.size_a - 2.0 * 3.2;
        assert_near(inner, PI * bore * part.height, 0.02, "inner wall");
    }
}

/// A nut hardly wider than the head bears on its own circle, centred on
/// the bolt.
#[test]
fn a_nut_of_nearly_the_size_of_the_head_has_its_own_ring() {
    let mut joint = sample("bolt-pattern");
    joint.fasteners[0].head_diameter = 16.6;
    joint.fasteners[0].nut.bearing_diameter = 18.0;
    let mesh = mesh(&joint);
    let hole = joint.fasteners[0].hole_diameter;
    for sets in &mesh.bolts {
        for (body, set, diameter) in [(0, &sets.nut, 18.0_f64), (1, &sets.head, 16.6)] {
            let expected = PI / 4.0 * (diameter.powi(2) - hole.powi(2));
            assert_near(area(&mesh, body, set, true), expected, 0.03, "ring");
        }
    }
    assert!(mesh.report.cut.is_empty(), "{:?}", mesh.report.cut);
}

/// A hole hardly narrower than the head leaves the inner edge of the
/// bearing ring next to the bottom of the cone.
#[test]
fn a_countersunk_head_bears_on_its_whole_ring() {
    for hole in [10.5, 11.0] {
        let mut joint = sample("countersunk-cover");
        joint.fasteners[0].hole_diameter = hole;
        let mesh = mesh(&joint);
        let cone = joint.fasteners[0].cone().expect("cone");
        let last = joint.bodies.len() - 1;
        for sets in &mesh.bolts {
            let found = area(&mesh, last, &sets.head, true);
            assert_near(found, cone.projected_area(), 0.06, "cone");
        }
    }
}

/// A ring that the edge of the plate cuts is reported with its share.
#[test]
fn a_head_over_the_edge_is_reported() {
    let mut joint = sample("bolt-pattern");
    let base = joint.patterns[0].clone();
    joint.patterns = [[-53.0, -75.0], [40.0, 75.0]]
        .iter()
        .enumerate()
        .map(|(index, [x, z])| {
            let mut pattern = base.clone();
            pattern.name = format!("S{}", index + 1);
            pattern.x = *x;
            pattern.z = *z;
            pattern
        })
        .collect();
    joint.fasteners[0].head_diameter = 18.0;
    let mesh = mesh(&joint);
    let head = mesh
        .report
        .cut
        .iter()
        .find(|ring| ring.bolt == 0 && !ring.nut);
    let share = head.expect("cut ring").share;
    assert!(share > 0.8 && share < 0.95, "{share}");
}
