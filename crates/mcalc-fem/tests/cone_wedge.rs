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
