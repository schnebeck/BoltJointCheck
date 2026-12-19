// BoltJointCheck - crates/bjc-fem/tests/mesh_round.rs
// Tests of the mesher on small round plates with one bolt on the axis.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::{Joint, Pattern, ShapeKind};
use bjc_fem::{mesh_joint, MeshSettings};

const OUTER: f64 = 30.0;
const HOLE: f64 = 11.0;
const THICKNESS: f64 = 10.0;
/// Edge lengths from which on the segment count of the settings decides the
/// corners of the hole, not the edge length.
const EDGES: [f64; 3] = [6.0, 10.0, 15.0];
const SEGMENTS: std::ops::RangeInclusive<usize> = 6..=32;

/// Two round plates with one M10 on the axis. `Ring` gives the plates a
/// bore of the hole diameter, `Disc` leaves the hole to the bolt.
fn plates(shape: ShapeKind) -> Joint {
    let mut joint = Joint::example();
    for body in &mut joint.bodies {
        body.shape = shape;
        body.size_a = OUTER;
        body.size_b = HOLE;
        body.thickness = THICKNESS;
    }
    let kind = &mut joint.fasteners[0];
    kind.diameter = 10.0;
    kind.pitch = 1.5;
    kind.hole_diameter = HOLE;
    kind.head_diameter = 16.0;
    kind.nut.bearing_diameter = 16.0;
    joint.patterns = vec![Pattern::single("S1", 0.0, 0.0)];
    joint
}

#[test]
fn round_plates_mesh_with_every_segment_count_and_edge_length() {
    for shape in [ShapeKind::Disc, ShapeKind::Ring] {
        let joint = plates(shape);
        for edge in EDGES {
            let mut nodes = [usize::MAX, 0];
            let mut angle = f64::MAX;
            let mut aspect = 0.0_f64;
            for segments in SEGMENTS {
                let settings = MeshSettings {
                    size: edge,
                    layer: edge,
                    hole_segments: segments,
                    ..MeshSettings::for_joint(&joint, 1.0, segments)
                };
                let mesh = match mesh_joint(&joint, &settings) {
                    Ok(mesh) => mesh,
                    Err(finding) => panic!("{shape:?}, edge {edge}, {segments}: {finding:?}"),
                };
                assert!(mesh.report.cut.is_empty());
                assert!(!mesh.report.coarsened);
                nodes = [
                    nodes[0].min(mesh.report.nodes),
                    nodes[1].max(mesh.report.nodes),
                ];
                angle = angle.min(mesh.report.plan_angle);
                aspect = aspect.max(mesh.report.aspect);
            }
            println!(
                "{shape:?}, edge {edge} mm: nodes {} to {}, plan angle from {angle:.1}, aspect to {aspect:.1}",
                nodes[0], nodes[1]
            );
        }
    }
}

#[test]
fn round_plates_mesh_on_both_levels() {
    for shape in [ShapeKind::Disc, ShapeKind::Ring] {
        let joint = plates(shape);
        for settings in [MeshSettings::coarse(&joint), MeshSettings::fine(&joint)] {
            let mesh = mesh_joint(&joint, &settings).expect("mesh of the round plates");
            assert_eq!(mesh.report.welded, 0.0);
        }
    }
}
