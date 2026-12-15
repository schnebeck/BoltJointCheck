// MCalc - crates/mcalc-fem/tests/mesh_outline.rs
// Polygons of round outlines next to holes close to the edge.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::assembly::JointKind;
use mcalc_core::model::{Body, Joint, Layout, Pattern, ShapeKind};
use mcalc_fem::frame::frame;
use mcalc_fem::frame_room::ROUND_SHARE;
use mcalc_fem::outline::segments;
use mcalc_fem::{mesh_joint, MeshSettings};

const OUTER: f64 = 105.0;
const CIRCLE: f64 = 100.0;
const HOLE: f64 = 4.5;
/// Wall between the holes and the outline of the plate.
const WALL: f64 = OUTER - CIRCLE - HOLE;

fn plate(shape: ShapeKind, sizes: [f64; 2], thickness: f64) -> Body {
    let mut body = Joint::example().bodies[0].clone();
    body.shape = shape;
    body.size_a = sizes[0];
    body.size_b = sizes[1];
    body.x = 0.0;
    body.z = 0.0;
    body.thickness = thickness;
    body
}

/// Solid round plate of 210 mm under a ring, eight M8 tapped into the
/// plate on a circle of 200 mm: half a millimetre of wall beside each hole.
fn thin_wall() -> Joint {
    let mut joint = Joint::example();
    joint.bodies = vec![
        plate(ShapeKind::Disc, [2.0 * OUTER, 0.0], 18.0),
        plate(ShapeKind::Ring, [300.0, 150.0], 28.0),
    ];
    joint.assembly.joint_kind = JointKind::Tapped;
    let kind = &mut joint.fasteners[0];
    kind.diameter = 8.0;
    kind.pitch = 1.25;
    kind.hole_diameter = 2.0 * HOLE;
    kind.head_diameter = 12.3;
    kind.nut.bearing_diameter = 12.3;
    kind.shank_length = 0.5 * 28.0;
    kind.bolt_length = 28.0 + 12.0;
    let mut pattern = Pattern::single("S", 0.0, 0.0);
    pattern.layout = Layout::Circle {
        count: 8,
        diameter: 2.0 * CIRCLE,
        angle: 0.0,
    };
    joint.patterns = vec![pattern];
    joint
}

/// Away from the holes the polygon of the plate outline stays within the
/// allowed share of the wall from its circle, on both levels.
#[test]
fn outline_polygon_keeps_the_thin_wall_beside_the_holes() {
    let joint = thin_wall();
    for settings in [MeshSettings::coarse(&joint), MeshSettings::fine(&joint)] {
        let built = frame(&joint, &settings).expect("frame");
        let outer = &built.regions[0].outer;
        let centres: Vec<[f64; 2]> = built.bolts.iter().map(|bolt| bolt.hole.center).collect();
        let away = |point: &&[f64; 2]| {
            let apart = |centre: &[f64; 2]| (point[0] - centre[0]).hypot(point[1] - centre[1]);
            centres
                .iter()
                .all(|centre| apart(centre) > HOLE + 2.0 * WALL)
        };
        let worst = outer
            .iter()
            .filter(away)
            .map(|point| (point[0].hypot(point[1]) - OUTER).abs())
            .fold(0.0, f64::max);
        println!("{} corners, largest departure {worst:.3} mm", outer.len());
        assert!(worst <= ROUND_SHARE * WALL + 1e-9, "departure {worst} mm");
    }
}

/// The plate still meshes on both levels.
#[test]
fn thin_wall_plate_meshes_on_both_levels() {
    let joint = thin_wall();
    for settings in [MeshSettings::coarse(&joint), MeshSettings::fine(&joint)] {
        let mesh = match mesh_joint(&joint, &settings) {
            Ok(mesh) => mesh,
            Err(finding) => panic!("{finding:?}"),
        };
        println!(
            "{} nodes, aspect {:.1}, {:.2} s",
            mesh.report.nodes, mesh.report.aspect, mesh.report.seconds
        );
    }
}

/// The segment count stays a multiple of four between the least count and
/// 720, also when the least count lies above 720.
#[test]
fn segment_count_stays_bounded() {
    assert_eq!(segments(10.0, 100.0, 16), 16);
    assert_eq!(segments(10.0, 1.0, 16), 64);
    assert_eq!(segments(10.0, 1e-6, 16), 720);
    assert_eq!(segments(10.0, 100.0, 5000), 720);
    assert_eq!(segments(10.0, f64::NAN, 18), 20);
}
