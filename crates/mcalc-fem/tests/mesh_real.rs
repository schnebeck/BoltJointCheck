// MCalc - crates/mcalc-fem/tests/mesh_real.rs
// Joints of practical proportions that have to mesh on both levels.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::assembly::JointKind;
use mcalc_core::model::{Body, Joint, Layout, Pattern, ShapeKind};
use mcalc_core::project::Project;
use mcalc_core::validate::{has_errors, validate, Section};
use mcalc_fem::{mesh_joint, MeshSettings};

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

/// A tapped joint of two bodies; the first carries the thread.
fn tapped(bodies: Vec<Body>, sizes: [f64; 4], layout: Layout, anchor: [f64; 2]) -> Joint {
    let mut joint = Joint::example();
    joint.bodies = bodies;
    joint.assembly.joint_kind = JointKind::Tapped;
    let kind = &mut joint.fasteners[0];
    kind.name = format!("M{}", sizes[0]);
    kind.diameter = sizes[0];
    kind.pitch = sizes[1];
    kind.hole_diameter = sizes[2];
    kind.head_diameter = sizes[3];
    kind.nut.bearing_diameter = sizes[3];
    let clamped = joint.bodies[1].thickness;
    kind.shank_length = 0.5 * clamped;
    kind.bolt_length = clamped + 1.5 * sizes[0];
    let mut pattern = Pattern::single("S", anchor[0], anchor[1]);
    pattern.layout = layout;
    joint.patterns = vec![pattern];
    joint
}

/// Solid round plate with eight M8 on a bolt circle close to its edge:
/// half a millimetre of wall is left between hole and outline.
fn thin_wall() -> Joint {
    let bodies = vec![
        plate("Plate", ShapeKind::Disc, [210.0, 0.0], 18.0),
        plate("Cover", ShapeKind::Ring, [300.0, 150.0], 28.0),
    ];
    let layout = Layout::Circle {
        count: 8,
        diameter: 200.0,
        angle: 0.0,
    };
    tapped(bodies, [8.0, 1.25, 9.0, 12.3], layout, [0.0, 0.0])
}

/// Two rectangular plates with four M4 whose heads sit 4.5 mm from the
/// long edge of the smaller plate.
fn small_rectangles() -> Joint {
    let bodies = vec![
        plate("Base", ShapeKind::Rectangle, [90.0, 90.0], 18.0),
        plate("Slide", ShapeKind::Rectangle, [52.0, 50.0], 10.0),
    ];
    let layout = Layout::Grid {
        count_x: 2,
        count_z: 2,
        spacing_x: 32.0,
        spacing_z: 41.0,
    };
    tapped(bodies, [4.0, 0.7, 4.5, 6.5], layout, [-16.0, -20.5])
}

fn ring_flange() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("flange-circle.mcalc")).expect("flange sample");
    project.joint
}

/// The joint passes the input checks without a finding that holds the
/// finite element run back and meshes on both levels below the node
/// ceiling of the level.
fn meshes(name: &str, joint: &Joint) {
    let issues = validate(joint);
    assert!(!has_errors(&issues), "{name}: {issues:?}");
    let held: Vec<_> = issues
        .iter()
        .filter(|issue| issue.kind.section() == Section::Fem)
        .collect();
    assert!(held.is_empty(), "{name}: {held:?}");
    for settings in [MeshSettings::coarse(joint), MeshSettings::fine(joint)] {
        let mesh = match mesh_joint(joint, &settings) {
            Ok(mesh) => mesh,
            Err(finding) => panic!("{name}: {finding:?}"),
        };
        let report = &mesh.report;
        assert_eq!(report.above, None, "{name}: {} nodes", report.nodes);
        let target = settings.node_target.unwrap_or(usize::MAX);
        println!(
            "{name}: {} nodes for {target}, aspect {:.1}, plan angle {:.1}, {:.2} s",
            report.nodes, report.aspect, report.plan_angle, report.seconds
        );
    }
}

#[test]
fn a_thin_wall_beside_the_holes_meshes() {
    meshes("thin wall", &thin_wall());
}

#[test]
fn heads_close_to_the_edge_of_a_small_plate_mesh() {
    meshes("small rectangles", &small_rectangles());
}

#[test]
fn the_ring_flange_meshes() {
    meshes("ring flange", &ring_flange());
}
