// MCalc - crates/mcalc-fem/tests/mesh_adjoining.rs
// Adjoining structures of every shape, solid and hollow, below and above, on both levels.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::adjoining::{span, Adjoining, Outline};
use mcalc_core::assembly::JointKind;
use mcalc_core::model::{Body, Joint, Layout, Pattern, ShapeKind};
use mcalc_core::validate::{has_errors, validate, Section};
use mcalc_fem::{mesh_joint, Mesh, MeshSettings};

/// Distance by which nodes may stand off a face they belong to.
const ON_FACE: f64 = 1e-9;
/// Depth inside the material of a structure from which a node of the body
/// face beneath it counts as covered; the polygons of circles cut a little
/// into the true outline.
const COVERED: f64 = 0.5;

fn plate(name: &str, shape: ShapeKind, sizes: [f64; 2], thickness: f64) -> Body {
    let mut body = Joint::example().bodies[0].clone();
    body.name = name.to_string();
    body.shape = shape;
    body.size_a = sizes[0];
    body.size_b = sizes[1];
    body.x = 0.0;
    body.z = 0.0;
    body.thickness = thickness;
    body
}

/// A tapped joint with M8 of two bodies of the shape: four bolts at
/// +-40 mm on a rectangle, eight on a circle of radius 60 mm otherwise.
fn joint(shape: ShapeKind) -> Joint {
    let (sizes, layout) = match shape {
        ShapeKind::Rectangle => (
            [120.0, 120.0],
            Layout::Grid {
                count_x: 2,
                count_z: 2,
                spacing_x: 80.0,
                spacing_z: 80.0,
            },
        ),
        ShapeKind::Disc | ShapeKind::Ring => (
            [200.0, 80.0],
            Layout::Circle {
                count: 8,
                diameter: 120.0,
                angle: 0.0,
            },
        ),
    };
    let mut joint = Joint::example();
    joint.bodies = vec![
        plate("Base", shape, sizes, 20.0),
        plate("Cover", shape, sizes, 15.0),
    ];
    joint.assembly.joint_kind = JointKind::Tapped;
    let kind = &mut joint.fasteners[0];
    kind.name = "M8".to_string();
    kind.diameter = 8.0;
    kind.pitch = 1.25;
    kind.hole_diameter = 9.0;
    kind.head_diameter = 13.0;
    kind.nut.bearing_diameter = 13.0;
    kind.shank_length = 7.5;
    kind.bolt_length = 27.0;
    let anchor = match shape {
        ShapeKind::Rectangle => -40.0,
        ShapeKind::Disc | ShapeKind::Ring => 0.0,
    };
    let mut pattern = Pattern::single("S", anchor, anchor);
    pattern.layout = layout;
    joint.patterns = vec![pattern];
    joint
}

/// A frame or tube along the outline, or a solid block or cylinder in the
/// middle between the bolts.
fn structure(shape: ShapeKind, hollow: bool) -> Adjoining {
    let (size, wall) = match (shape, hollow) {
        (ShapeKind::Rectangle, true) => (120.0, Some(8.0)),
        (ShapeKind::Ring, _) => (200.0, Some(12.0)),
        (_, true) => (200.0, Some(10.0)),
        (_, false) => (50.0, None),
    };
    Adjoining {
        size_a: size,
        size_b: size,
        x: 0.0,
        z: 0.0,
        height: 25.0,
        wall,
    }
}

/// Distance of the point from the boundary of the outline.
fn off(outline: Outline, point: [f64; 2]) -> f64 {
    outline.distance(point) + outline.depth(point)
}

fn plan(node: [f64; 3]) -> [f64; 2] {
    [node[0], node[2]]
}

/// Face sets of the structure and of the body face beneath it.
fn check_sets(name: &str, mesh: &Mesh, joint: &Joint, body: usize) {
    let part = joint.bodies[body].adjoining.expect("structure");
    let shape = joint.bodies[body].shape;
    let reach = span(joint, body).expect("span");
    let below = body == 0;
    let faces = &mesh.faces[body];
    let end = if below { reach[0] } else { reach[1] };
    assert!(!faces.end.is_empty(), "{name}: no end");
    for node in &faces.end {
        assert!((mesh.nodes[*node][1] - end).abs() < ON_FACE, "{name}: end");
    }
    assert!(!faces.adjoining_outer.is_empty(), "{name}: no outer");
    let hollow = part.inner(shape);
    assert_eq!(
        hollow.is_some(),
        !faces.adjoining_inner.is_empty(),
        "{name}: inner"
    );
    let outer = part.outer(shape);
    for (set, inside) in [
        (&faces.adjoining_outer, false),
        (&faces.adjoining_inner, true),
    ] {
        for node in set {
            let place = mesh.nodes[*node];
            let height = place[1];
            assert!(
                height > reach[0] - ON_FACE && height < reach[1] + ON_FACE,
                "{name}"
            );
            let from_outer = off(outer, plan(place));
            let from_inner = hollow.map_or(f64::MAX, |inner| off(inner, plan(place)));
            assert_eq!(from_inner < from_outer, inside, "{name}: lateral side");
        }
    }
    let beneath = if below { &faces.bottom } else { &faces.top };
    for node in beneath {
        let point = plan(mesh.nodes[*node]);
        let open = hollow.map_or(0.0, |inner| inner.depth(point));
        let covered = outer.depth(point) > COVERED
            && hollow.is_none_or(|inner| inner.distance(point) > COVERED);
        assert!(
            !covered || open > 0.0,
            "{name}: covered node {point:?} in the body face"
        );
    }
}

fn meshes(shape: ShapeKind, hollow: bool, body: usize) {
    let name = format!("{shape:?} hollow {hollow} on body {body}");
    let mut joint = joint(shape);
    joint.bodies[body].adjoining = Some(structure(shape, hollow));
    let issues = validate(&joint);
    assert!(!has_errors(&issues), "{name}: {issues:?}");
    let held: Vec<_> = issues
        .iter()
        .filter(|issue| issue.kind.section() == Section::Fem)
        .collect();
    assert!(held.is_empty(), "{name}: {held:?}");
    for settings in [MeshSettings::coarse(&joint), MeshSettings::fine(&joint)] {
        let mesh = match mesh_joint(&joint, &settings) {
            Ok(mesh) => mesh,
            Err(finding) => panic!("{name}: {finding:?}"),
        };
        assert_eq!(
            mesh.report.above, None,
            "{name}: {} nodes",
            mesh.report.nodes
        );
        check_sets(&name, &mesh, &joint, body);
        println!(
            "{name}: {} nodes, aspect {:.1}",
            mesh.report.nodes, mesh.report.aspect
        );
    }
}

#[test]
fn a_rectangular_frame_meshes_below_and_above() {
    meshes(ShapeKind::Rectangle, true, 0);
    meshes(ShapeKind::Rectangle, true, 1);
}

#[test]
fn a_solid_block_meshes_below_and_above() {
    meshes(ShapeKind::Rectangle, false, 0);
    meshes(ShapeKind::Rectangle, false, 1);
}

#[test]
fn a_tube_on_a_disc_meshes_below_and_above() {
    meshes(ShapeKind::Disc, true, 0);
    meshes(ShapeKind::Disc, true, 1);
}

#[test]
fn a_solid_cylinder_on_a_disc_meshes_below_and_above() {
    meshes(ShapeKind::Disc, false, 0);
    meshes(ShapeKind::Disc, false, 1);
}

#[test]
fn a_tube_on_a_ring_meshes_below_and_above() {
    meshes(ShapeKind::Ring, true, 0);
    meshes(ShapeKind::Ring, true, 1);
}
