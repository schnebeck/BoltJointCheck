// MCalc - crates/mcalc-fem/tests/tet_groove.rs
// Ring groove in an interface: volume of the free mesh at several places
// and widths, open gap over the groove, refusal of the extruding mesher and
// the O-ring force of a solved sample.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::fem::MeshLevel;
use mcalc_core::model::Joint;
use mcalc_core::oring::{line_force, squeeze, Medium, ORing, RingForce};
use mcalc_core::project::Project;
use mcalc_core::validate::{blocks_fem, validate};
use mcalc_fem::mesh::Mesh;
use mcalc_fem::settings::MeshSettings;
use mcalc_fem::tet::build::tet_mesh;
use mcalc_fem::{analyse, mesh_joint, Finding, Options};
use tet_mesher::shape::volume6;

fn sample() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("flange-groove.mcalc")).expect("sample");
    let mut joint = project.joint;
    joint.fem.mesh = MeshLevel::Coarse;
    joint
}

fn body_volume(mesh: &Mesh, body: usize) -> f64 {
    let elements = mesh.bodies[body].elements.clone();
    let corners =
        |element: usize| [0, 1, 2, 3].map(|slot| mesh.nodes[mesh.elements[element][slot]]);
    elements
        .map(|element| volume6(corners(element)) / 6.0)
        .sum()
}

#[test]
fn the_sample_is_valid_for_the_fem_calculation() {
    let issues = validate(&sample());
    assert!(!blocks_fem(&issues), "{issues:?}");
}

#[test]
fn the_groove_removes_its_volume_and_leaves_an_open_gap() {
    let joint = sample();
    let groove = joint.bodies[0].groove.expect("groove");
    let grooved = tet_mesh(&joint).unwrap_or_else(|finding| panic!("{finding:?}"));
    let mut plain = joint.clone();
    plain.bodies[0].groove = None;
    let full = tet_mesh(&plain).unwrap_or_else(|finding| panic!("{finding:?}"));
    let removed = body_volume(&full, 0) - body_volume(&grooved, 0);
    let expected = groove.area() * groove.depth;
    assert!(
        (removed - expected).abs() < 0.02 * expected,
        "removed {removed:.1} mm^3, groove {expected:.1} mm^3"
    );
    let interface = &grooved.interfaces[0];
    assert!(!interface.pairs.is_empty());
    // Mid-side nodes of edges along a wall lie inside the circle by the
    // sagitta of the edge, far less than this margin.
    let margin = 0.1;
    for [lower, _] in &interface.pairs {
        let [x, _, z] = grooved.nodes[*lower];
        let radius = x.hypot(z);
        let inside = radius > groove.inner() + margin && radius < groove.outer() - margin;
        assert!(!inside, "pair in the groove at radius {radius}");
    }
}

/// Volume of body 0 of the mesh of the joint with the groove of the
/// diameter and width, in place of the groove of the sample.
fn grooved_volume(joint: &Joint, diameter: f64, width: f64) -> f64 {
    let mut joint = joint.clone();
    let mut groove = joint.bodies[0].groove.expect("groove");
    groove.diameter = diameter;
    groove.width = width;
    joint.bodies[0].groove = Some(groove);
    let mesh =
        tet_mesh(&joint).unwrap_or_else(|finding| panic!("groove {diameter}/{width}: {finding:?}"));
    body_volume(&mesh, 0)
}

/// The liquid groove of the sample ring, centre 204.55 mm, width 5.3 mm,
/// stands over the wall of the tube below the flange, its inner wall
/// 1.6 mm outside the inner wall of the tube; the walls of the tube keep
/// their own circle.
#[test]
fn the_liquid_groove_of_the_sample_removes_its_volume() {
    let mut joint = sample();
    let mut groove = joint.bodies[0].groove.expect("groove");
    groove.ring = groove.ring.map(|ring| ORing {
        medium: Medium::Liquid,
        ..ring
    });
    groove.fit();
    assert!(
        (groove.diameter - 204.55).abs() < 1e-9,
        "{}",
        groove.diameter
    );
    assert_eq!(groove.width, 5.3);
    joint.bodies[0].groove = Some(groove);
    let grooved = tet_mesh(&joint).unwrap_or_else(|finding| panic!("{finding:?}"));
    let mut plain = joint.clone();
    plain.bodies[0].groove = None;
    let full = tet_mesh(&plain).unwrap_or_else(|finding| panic!("{finding:?}"));
    let removed = body_volume(&full, 0) - body_volume(&grooved, 0);
    let expected = groove.area() * groove.depth;
    assert!(
        (removed - expected).abs() < 0.005 * expected,
        "removed {removed:.1} mm^3, groove {expected:.1} mm^3"
    );
}

/// Grooves between the bolt circle and the outline, with the inner wall
/// near the inner wall of the tube below and away from it, remove their
/// volume.
#[test]
fn grooves_across_the_flange_remove_their_volume() {
    let joint = sample();
    let mut plain = joint.clone();
    plain.bodies[0].groove = None;
    let full = tet_mesh(&plain).unwrap_or_else(|finding| panic!("{finding:?}"));
    let whole = body_volume(&full, 0);
    let depth = joint.bodies[0].groove.expect("groove").depth;
    for [diameter, width] in [[201.0, 4.8], [201.5, 4.8], [202.5, 5.3], [206.0, 3.6]] {
        let removed = whole - grooved_volume(&joint, diameter, width);
        let expected = std::f64::consts::PI * diameter * width * depth;
        assert!(
            (removed - expected).abs() < 0.005 * expected,
            "groove {diameter}/{width}: removed {removed:.1} mm^3, groove {expected:.1} mm^3"
        );
    }
}

#[test]
fn the_extruding_mesher_refuses_the_groove_by_name() {
    let joint = sample();
    let found = mesh_joint(&joint, &MeshSettings::coarse(&joint));
    assert_eq!(found.err(), Some(Finding::Groove { body: 0 }));
}

/// The clamp force under preload and the force of the ring, for a check
/// that the ring takes its force from the preload.
fn clamp_and_ring(joint: &Joint) -> (f64, f64, f64, mcalc_fem::result::SealResult) {
    let analysis =
        analyse(joint, &Options::default()).unwrap_or_else(|finding| panic!("{finding:?}"));
    assert_eq!(analysis.bolts.len(), joint.bolts().len());
    assert!(analysis.bolts.iter().all(|bolt| bolt.force.is_finite()));
    let preload: f64 = analysis.bolts.iter().map(|bolt| bolt.preload).sum();
    let clamp = analysis.interfaces[0].clamp_preload;
    let seal = analysis.seals.first().expect("ring result").clone();
    (preload, clamp, seal.force[0], seal)
}

#[test]
fn the_ring_force_under_preload_follows_the_installed_squeeze() {
    let joint = sample();
    let groove = joint.bodies[0].groove.expect("groove");
    let ring = groove.ring.expect("ring");
    let cord = ring.ring().expect("size").d2;
    let installed = squeeze(cord, groove.depth);
    let expected = line_force(ring.modulus(), cord, installed) * groove.length();
    let (preload, clamp, force, seal) = clamp_and_ring(&joint);
    assert!(
        (force - expected).abs() < 0.03 * expected,
        "ring {force:.0} N, formula {expected:.0} N"
    );
    assert!(
        (clamp - (preload - force)).abs() < 0.01 * preload,
        "clamp {clamp:.0} N, preload {preload:.0} N, O-ring {force:.0} N"
    );
    let [_, under_load] = seal.squeeze;
    let least = under_load.expect("squeeze under load");
    assert!(least > 0.0 && least < installed, "squeeze {least}");
    // The moment lifts the cover off the groove, so the ring relaxes.
    assert!(seal.force[1] < seal.force[0], "ring {:?} N", seal.force);
    assert!(seal.follows);
}

#[test]
fn a_constant_ring_force_lowers_the_clamp_force_by_its_total() {
    let mut joint = sample();
    let mut groove = joint.bodies[0].groove.expect("groove");
    groove.ring = groove.ring.map(|ring| ORing {
        force: RingForce::PerLength,
        ..ring
    });
    groove.force = 3.0;
    joint.bodies[0].groove = Some(groove);
    let (preload, clamp, force, seal) = clamp_and_ring(&joint);
    let expected = groove.total_force();
    assert!((force - expected).abs() < 1e-6 * expected, "{force} N");
    assert!(
        (clamp - (preload - expected)).abs() < 0.01 * preload,
        "clamp {clamp:.0} N, preload {preload:.0} N, O-ring {expected:.0} N"
    );
    assert!(!seal.follows);
}
