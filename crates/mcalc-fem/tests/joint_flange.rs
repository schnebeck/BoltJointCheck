// MCalc - crates/mcalc-fem/tests/joint_flange.rs
// Tests of the joint model at the flange sample under a bending moment.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reference: the ring variant of the flange in tools/fem_reference, solved
//! with CalculiX on its fine mesh with solid bolts, contact under the heads,
//! friction 0.1 in the interface, 10 959 N preload and 2400 N m. Its
//! additional bolt forces are 211 N at S-1, 118 N at S-2, 2 N at S-3, 20 N
//! at S-4 and 34 N at S-5 (dist/fem/flange-summary.csv, ring, fine). The
//! reference has no tube under the inner flange and takes the moment at
//! the lower face of the ring; the tests take the tube off the sample.

use std::path::PathBuf;
use std::sync::OnceLock;

use mcalc_core::fem::{BodyFace, Face};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, BoltMode, Options, Sliding};

const PRELOAD: f64 = 10_959.0;
/// Additional bolt forces of the reference at S-1 to S-5 in N.
const REFERENCE: [f64; 5] = [211.0, 118.5, 2.0, 20.1, 34.5];
/// Largest additional bending moment of the reference over its three shank
/// sections at S-1 to S-5 in N mm (dist/fem/flange-summary.csv, ring, fine).
const REFERENCE_BENDING: [f64; 5] = [236.7, 192.9, 123.0, 122.9, 149.0];
/// Forces of the coarse mesh with Coulomb friction in the interface and the
/// bolt as a plain cylinder over the clamp length, completed by the springs
/// of head and engaged length that VDI 2230 Blatt 1, 5.1.1, gives a bolt:
/// a solid bolt deforms in its head and in the thread region as well.
const MEASURED: [f64; 5] = [171.0, 92.7, -5.9, 22.5, 42.5];
/// Largest difference to the measured forces in N.
const BAND: f64 = 6.0;
/// Largest difference to the reference relative to its force at S-1. The
/// springs stand for a threaded core, the reference bolt has a bonded smooth
/// one, so the model is a little softer and lies up to 40 N below it.
const NEAR: f64 = 0.22;
/// Largest relative difference of the bending moment M_SA, the largest
/// along the bolt, to the largest section moment of the reference: from 2 %
/// above to 15 % below it.
const BENDING_SHARE: f64 = 0.18;
/// Largest difference of two mirrored bolts relative to the force at S-1.
const MIRROR: f64 = 0.02;

fn flange() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("flange-circle.mcalc")).expect("sample file");
    let mut joint = project.joint;
    joint.fem.preload = Some(PRELOAD);
    joint.bodies[0].adjoining = None;
    joint.fem.load = Some(BodyFace {
        body: 0,
        face: Face::Bottom,
    });
    joint
}

fn cylinder() -> Options {
    Options {
        mode: BoltMode::CylinderEnds,
        ..Options::default()
    }
}

/// The flange under its moment, calculated once for all tests.
fn loaded() -> &'static Analysis {
    static FOUND: OnceLock<Analysis> = OnceLock::new();
    FOUND.get_or_init(|| analyse(&flange(), &cylinder()).expect("result"))
}

#[test]
fn bolt_forces_follow_the_solid_reference() {
    let analysis = loaded();
    for (index, bolt) in analysis.bolts.iter().enumerate() {
        println!(
            "{}: F_SA {:.1} N, M {:.1} N mm",
            bolt.name, bolt.added, bolt.bending
        );
        assert!((bolt.preload - PRELOAD).abs() < 1e-9, "bolt {index}");
    }
    let found = |index: usize| analysis.bolts[index].added;
    for (index, measured) in MEASURED.iter().enumerate() {
        let apart = (found(index) - measured).abs();
        assert!(apart < BAND, "bolt {index}: {}", found(index));
    }
    for (index, reference) in REFERENCE.iter().enumerate() {
        let apart = (found(index) - reference).abs();
        assert!(
            apart < NEAR * REFERENCE[0],
            "bolt {index}: {}",
            found(index)
        );
    }
    for (index, reference) in REFERENCE_BENDING.iter().enumerate() {
        let bending = analysis.bolts[index].bending;
        let share = (bending - reference).abs() / reference;
        assert!(share < BENDING_SHARE, "bolt {index}: {bending}");
    }
    assert_eq!(analysis.sliding, Sliding::Followed);
}

/// The moment acts about z, so the bolts S-2 and S-8, S-3 and S-7, S-4 and
/// S-6 mirror each other.
#[test]
fn result_mirrors_at_the_load_plane() {
    let bolts = &loaded().bolts;
    let scale = bolts[0].added.abs();
    for (first, second) in [(1, 7), (2, 6), (3, 5)] {
        let apart = (bolts[first].added - bolts[second].added).abs();
        assert!(apart < MIRROR * scale, "{first} and {second}: {apart}");
    }
}

#[test]
fn moment_opens_part_of_the_interface() {
    let face = loaded().interfaces[0];
    assert!(face.open_share > face.open_share_preload);
    assert!(face.open_share < 1.0);
    assert!(face.clamp > 0.0);
}

#[test]
fn without_loads_every_bolt_keeps_its_preload() {
    let mut joint = flange();
    joint.loads.clear();
    let analysis = analyse(&joint, &cylinder()).expect("result");
    for bolt in &analysis.bolts {
        assert!(
            bolt.added.abs() < 1e-4 * PRELOAD,
            "{}: {}",
            bolt.name,
            bolt.added
        );
    }
    let face = analysis.interfaces[0];
    assert!((face.open_share - face.open_share_preload).abs() < 0.01);
    // The bolts carry bending and shear under preload, so the contact rounds
    // end on a state that holds the sum of the preloads to a few millionths.
    let whole = PRELOAD * analysis.bolts.len() as f64;
    assert!((face.clamp / whole - 1.0).abs() < 1e-5, "{}", face.clamp);
}
