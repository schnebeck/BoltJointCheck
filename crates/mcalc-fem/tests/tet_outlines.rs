// MCalc - crates/mcalc-fem/tests/tet_outlines.rs
// Random joints with holes and counterbores close to an outline, or with a
// hollow structure of a thin wall, mesh with the volume of every body and
// positive tetrahedra; the hollow structure goes through the analysis.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#[path = "common/drawn.rs"]
mod drawn;
#[path = "common/valid.rs"]
mod valid;

use mcalc_core::fem::MeshLevel;
use mcalc_core::model::Load;
use mcalc_fem::check_measure::expected_volume;
use mcalc_fem::check_topology::corners;
use mcalc_fem::tet::build::{grade, tet_mesh};
use mcalc_fem::tet::surface::frame_of;
use mcalc_fem::{analyse, Options};
use tet_mesher::shape::volume6;

/// Share by which the volume of a body may differ from that of its true
/// circles: the frame shifts loops that run close by a little.
const VOLUME: f64 = 0.02;

/// Cases of seed 1 of the long run: holes that come within a fraction of a
/// millimetre of an outline (293, 310, 346) and counterbores that reach
/// across the outline of the upper body where it follows the outline of
/// the body below (362), and a disc of 40.3 mm with a hollow structure of
/// 21.3 mm and a wall of 1.45 mm, thinner than the reach by which outlines
/// join (195).
const CASES: [(usize, MeshLevel); 7] = [
    (195, MeshLevel::Coarse),
    (195, MeshLevel::Fine),
    (293, MeshLevel::Coarse),
    (310, MeshLevel::Coarse),
    (346, MeshLevel::Coarse),
    (362, MeshLevel::Coarse),
    (362, MeshLevel::Fine),
];

/// Share by which the cross-section of a structure in the frame may differ
/// from that of its input.
const SECTION: f64 = 0.05;

/// Axial load on the joint of case 195 with a standard thread, in N.
const LOAD: f64 = 50.0;

#[test]
fn openings_close_to_an_outline_mesh_with_the_volume_of_every_body() {
    for (case, level) in CASES {
        let mut joint = drawn::case(1, case);
        joint.fem.mesh = level;
        let name = format!("case {case} {level:?}");
        let mesh = tet_mesh(&joint).unwrap_or_else(|finding| panic!("{name}: {finding:?}"));
        for index in 0..mesh.elements.len() {
            let size = volume6(corners(&mesh, index));
            assert!(size > 0.0, "{name}: element {index} volume {size}");
        }
        for body in 0..mesh.bodies.len() {
            let found: f64 = mesh.bodies[body]
                .elements
                .clone()
                .map(|element| volume6(corners(&mesh, element)) / 6.0)
                .sum();
            let exact = expected_volume(&mesh, &joint, body, false);
            let off = (found - exact) / exact;
            assert!(
                off.abs() < VOLUME,
                "{name}: body {body} volume off by {off}"
            );
        }
    }
}

#[test]
fn a_hollow_structure_with_a_wall_thinner_than_the_reach_keeps_its_section() {
    let joint = drawn::case(1, 195);
    let body = joint
        .bodies
        .iter()
        .position(|body| body.adjoining.is_some())
        .expect("case 195 carries a structure");
    let given = joint.bodies[body].adjoining.expect("a structure");
    assert!(given.wall.is_some_and(|wall| wall < 2.0), "{given:?}");
    let exact = given.area(joint.bodies[body].shape);
    for level in MeshLevel::ALL {
        let (grade, segments) = grade(level);
        let (frame, _) = frame_of(&joint, grade, segments).expect("a frame");
        let loops = frame.regions[body].adjoining.as_ref().expect("loops");
        let off = (loops.area() - exact) / exact;
        assert!(off.abs() < SECTION, "{level:?}: section off by {off}");
    }
}

/// Case 195 with the standard thread M3 (hole 3.4 mm, bearing 4.57 mm, bolt
/// length 4 mm) in place of the drawn thread of 2.74 mm, a disc of 3 mm
/// clamped onto the disc with the hollow structure, and an axial load of
/// 50 N: on the fine free mesh the joint goes the whole way through the
/// analysis, and bolt and plates share the load, F_SA + F_PA = F_A.
#[test]
fn the_hollow_structure_of_case_195_carries_a_tapped_m3_through_the_analysis() {
    let mut joint = drawn::case(1, 195);
    let fastener = &mut joint.fasteners[0];
    fastener.name = String::from("M3");
    fastener.diameter = 3.0;
    fastener.pitch = 0.5;
    fastener.head_diameter = 4.57;
    fastener.hole_diameter = 3.4;
    fastener.nut.bearing_diameter = 4.6;
    fastener.shank_length = 0.0;
    fastener.bolt_length = 4.0;
    let mut cover = joint.bodies[0].clone();
    cover.name = String::from("C40");
    cover.thickness = 3.0;
    cover.adjoining = None;
    joint.bodies.push(cover);
    joint.loads = vec![Load {
        name: String::from("L1"),
        point: [0.0, 3.0, 0.0],
        force: [0.0, LOAD, 0.0],
        moment: [0.0; 3],
        plate_pressure: false,
    }];
    joint.fem.mesh = MeshLevel::Fine;
    let analysis = analyse(&joint, &Options::default()).expect("an analysis");
    let bolt = &analysis.bolts[0];
    let carried = bolt.added + bolt.plate_relief;
    assert!(
        (carried - LOAD).abs() < 0.02 * LOAD,
        "F_SA {} N and F_PA {} N against {LOAD} N",
        bolt.added,
        bolt.plate_relief
    );
}
