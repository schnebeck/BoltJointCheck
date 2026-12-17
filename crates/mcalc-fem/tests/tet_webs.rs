// MCalc - crates/mcalc-fem/tests/tet_webs.rs
// A thin web between a bolt hole and the outline of a structure refines the
// mesh within its body only.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The flange sample gets a tube of 207.6 mm outer diameter, 10 mm wall and
//! 100 mm height under its inner flange: the inner face of the tube stands
//! 0.5 mm outside the holes of 6.6 mm on the bolt circle of radius 90 mm.
//! The web between hole and tube asks for short edges within its patch
//! between hole and tube in the inner flange. At the hole centre, outside
//! the patch, it asks for longer ones; 50 mm down the tube the field is
//! that of the joint without webs. Two bolts whose holes stand 0.5 mm
//! apart leave a web between them that the mesh resolves as well.

use std::path::PathBuf;

use mcalc_core::fem::MeshLevel;
use mcalc_core::model::{Joint, Layout};
use mcalc_core::project::Project;
use mcalc_fem::check_topology::corners;
use mcalc_fem::tet::build::{grade, tet_mesh};
use mcalc_fem::tet::surface::surface;
use tet_mesher::shape::volume6;

/// Distance down the tube from the lower face of the inner flange.
const DOWN: f64 = 50.0;
/// Least distance of a hole centre from the patch of its web: the hole
/// radius of 3.3 mm less the sag of the hole polygon.
const INSIDE: f64 = 3.0;

fn gap(one: [f64; 2], two: [f64; 2]) -> f64 {
    (one[0] - two[0]).hypot(one[1] - two[1])
}

fn flange_with_close_tube() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("flange-circle.mcalc")).expect("sample file");
    let mut joint = project.joint;
    let tube = joint.bodies[0]
        .adjoining
        .as_mut()
        .expect("tube of the sample");
    tube.size_a = 207.6;
    tube.height = 100.0;
    tube.wall = Some(10.0);
    joint.fem.mesh = MeshLevel::Coarse;
    joint
}

#[test]
fn a_web_keeps_its_edge_length_within_its_patch_and_body() {
    let joint = flange_with_close_tube();
    let (grade, segments) = grade(MeshLevel::Coarse);
    let field = surface(&joint, grade, segments).expect("surface").field;
    assert!(!field.webs.is_empty(), "no web between hole and tube");
    let mut plain = field.clone();
    plain.webs.clear();
    let growth = field.grade.growth;
    for web in &field.webs {
        let [low, high] = web.height;
        let edge = web.contour[0];
        let within = field.size_at([edge[0], (low + high) / 2.0, edge[1]]);
        assert!(
            within <= web.size + 1e-9,
            "web at {edge:?}: {within} in its body"
        );
        let far = [edge[0], low - DOWN, edge[1]];
        let wanted = plain.size_at(far);
        let found = field.size_at(far);
        assert!(
            (found - wanted).abs() < 1e-9,
            "web at {edge:?}: {found} down the tube, {wanted} without webs"
        );
        let zone = field
            .zones
            .iter()
            .min_by(|one, two| gap(one.center, edge).total_cmp(&gap(two.center, edge)))
            .expect("bolt zone");
        let centre = [zone.center[0], (low + high) / 2.0, zone.center[1]];
        let away = web.wish(growth, centre);
        assert!(
            away >= web.size + growth * INSIDE,
            "web at {edge:?}: {away} at the hole centre, outside its patch"
        );
    }
}

#[test]
fn a_tube_close_to_the_holes_meshes_with_positive_tetrahedra() {
    let joint = flange_with_close_tube();
    let mesh = tet_mesh(&joint).expect("mesh");
    for index in 0..mesh.elements.len() {
        let size = volume6(corners(&mesh, index));
        assert!(size > 0.0, "element {index} volume {size}");
    }
}

/// Gap between the holes of the two bolts of `close_holes`.
const HOLE_GAP: f64 = 0.5;

/// The example joint with two bolts in a line whose holes stand 0.5 mm
/// apart; their heads overlap, which the input check only warns about.
fn close_holes() -> Joint {
    let mut joint = Joint::example();
    let hole = joint.fasteners[0].hole_diameter;
    joint.patterns.truncate(1);
    let pattern = &mut joint.patterns[0];
    pattern.layout = Layout::Line {
        count: 2,
        spacing: hole + HOLE_GAP,
        angle: 0.0,
    };
    pattern.x = -(hole + HOLE_GAP) / 2.0;
    pattern.z = 0.0;
    joint.fem.mesh = MeshLevel::Coarse;
    joint
}

#[test]
fn two_close_holes_leave_a_web_between_them() {
    let joint = close_holes();
    let (grade, segments) = grade(MeshLevel::Coarse);
    // The rings of the two overlapping heads do not close as fine bearing
    // rings; the mesher leaves them out (see `tet_mesh`).
    let grade = mcalc_fem::tet::field::Grade {
        bearing: false,
        ..grade
    };
    let field = surface(&joint, grade, segments).expect("surface").field;
    let between = |web: &&mcalc_fem::tet::web::Web| {
        web.contour
            .iter()
            .all(|point| point[0].abs() < 1.0 + HOLE_GAP)
    };
    let found = field.webs.iter().filter(between).count();
    assert!(
        found >= joint.bodies.len(),
        "{found} webs between the holes"
    );
    let mesh = tet_mesh(&joint).expect("mesh");
    for index in 0..mesh.elements.len() {
        let size = volume6(corners(&mesh, index));
        assert!(size > 0.0, "element {index} volume {size}");
    }
    println!("{found} webs, {} nodes", mesh.nodes.len());
}
