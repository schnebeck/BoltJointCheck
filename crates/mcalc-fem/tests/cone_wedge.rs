// MCalc - crates/mcalc-fem/tests/cone_wedge.rs
// The wedge force of countersunk heads on the cones of their countersinks.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sample `countersunk-cover`: four screws ISO 10642 - M10 in
//! countersinks of 90 degrees. Under the preload alone the cone carries
//! the preload along the axis. While the head slides down the cone the
//! radial force is (cos theta - mu_K sin theta) / (sin theta + mu_K cos
//! theta) of the axial one, with friction that holds it up to the
//! ratio for mu_K = 0, 1; the wedge force lies between those two.

use std::path::PathBuf;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Options};

fn sample() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("countersunk-cover.mcalc")).expect("sample");
    project.joint
}

#[test]
fn the_cone_takes_the_preload_and_a_wedge_force() {
    let joint = sample();
    let analysis = analyse(&joint, &Options::default()).unwrap_or_else(|f| panic!("{f:?}"));
    let friction = joint.fasteners[0].friction_head;
    let half = joint.fasteners[0]
        .countersunk
        .expect("countersunk")
        .angle
        .to_radians()
        / 2.0;
    let sliding = (half.cos() - friction * half.sin()) / (half.sin() + friction * half.cos());
    for (bolt, wedge) in analysis.bolts.iter().zip(&analysis.wedges) {
        let wedge = wedge.expect("wedge");
        let share = wedge.radial / wedge.axial;
        println!(
            "{}: preload {:.0} N, axial {:.0} N, radial {:.0} N, radial / axial {share:.3}, sliding {sliding:.3}",
            bolt.name, bolt.preload, wedge.axial, wedge.radial
        );
        assert!((wedge.axial / bolt.preload - 1.0).abs() < 0.02, "{wedge:?}");
        assert!(share > 0.9 * sliding && share < 1.0 / half.tan(), "{share}");
    }
}

/// The solid bolt takes the countersunk head as the cone of the
/// countersink and comes close to the beam in its additional force.
#[test]
fn a_solid_bolt_seats_its_countersunk_head_in_the_cone() {
    let joint = sample();
    let beam = analyse(&joint, &Options::default()).unwrap_or_else(|f| panic!("beam {f:?}"));
    let options = Options {
        mode: mcalc_fem::BoltMode::Solid,
        ..Options::default()
    };
    let solid = analyse(&joint, &options).unwrap_or_else(|f| panic!("solid {f:?}"));
    for (beam, solid) in beam.bolts.iter().zip(&solid.bolts) {
        println!(
            "{}: F_SA beam {:.1} N, solid {:.1} N; M_SA beam {:.0}, solid {:.0} N mm",
            beam.name, beam.added, solid.added, beam.bending, solid.bending
        );
        assert!(solid.added.is_finite() && solid.bending.is_finite());
    }
    let largest = |analysis: &mcalc_fem::Analysis| {
        analysis
            .bolts
            .iter()
            .map(|bolt| bolt.added.abs())
            .fold(0.0, f64::max)
    };
    let ratio = largest(&solid) / largest(&beam);
    assert!((0.5..2.0).contains(&ratio), "solid over beam {ratio}");
}

/// With contact in the bearings the head of the solid bolt bears on the
/// cone through pairs along the normal of the cone and carries the preload.
#[test]
fn a_solid_countersunk_head_bears_on_the_cone_by_contact() {
    let mut joint = sample();
    joint.fem.solid.bearing = mcalc_core::fem_solid::Bearing::Contact;
    let options = Options {
        mode: mcalc_fem::BoltMode::Solid,
        ..Options::default()
    };
    let solid = analyse(&joint, &options).unwrap_or_else(|f| panic!("solid {f:?}"));
    for bolt in &solid.bolts {
        println!(
            "{}: preload {:.0} N, F_SA {:.1} N, M_SA {:.0} N mm",
            bolt.name, bolt.preload, bolt.added, bolt.bending
        );
        assert!(bolt.added.is_finite() && bolt.added.abs() < 0.01 * bolt.preload);
    }
}
