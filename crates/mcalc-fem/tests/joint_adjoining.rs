// MCalc - crates/mcalc-fem/tests/joint_adjoining.rs
// The flange sample with and without the tube under its inner flange.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sample carries a tube of 220 mm outer diameter, 12 mm wall and
//! 30 mm height under its inner flange; the moment enters at the end of
//! the tube. The tube stands outside the bolt circle of radius 90 mm:
//! its wall pulls the flange open beyond the bolts, and the bolts take a
//! larger share of the moment. On the coarse mesh S-1 gets 239.2 N at the
//! end of the tube, 210.3 N with the moment at the free part of the lower
//! face of the inner flange, between bore and tube, and 191.0 N without
//! the tube at the whole lower face.

use std::path::PathBuf;
use std::sync::OnceLock;

use mcalc_core::fem::{BodyFace, Face};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, Options};

fn flange() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("flange-circle.mcalc")).expect("sample file");
    project.joint
}

fn lower_face() -> Option<BodyFace> {
    Some(BodyFace {
        body: 0,
        face: Face::Bottom,
    })
}

fn added(joint: &Joint) -> f64 {
    let analysis: Analysis = analyse(joint, &Options::default()).expect("result");
    let bolt = &analysis.bolts[0];
    println!("{}: F_SA {:.1} N", bolt.name, bolt.added);
    bolt.added
}

/// Additional force of S-1 with the moment at the end of the tube.
fn at_the_end() -> f64 {
    static FOUND: OnceLock<f64> = OnceLock::new();
    *FOUND.get_or_init(|| added(&flange()))
}

#[test]
fn the_sample_takes_the_moment_at_the_end_of_the_tube() {
    let joint = flange();
    let tube = joint.bodies[0].adjoining.expect("tube");
    assert_eq!([tube.size_a, tube.height], [220.0, 30.0]);
    assert_eq!(tube.wall, Some(12.0));
    let end = BodyFace {
        body: 0,
        face: Face::End,
    };
    assert_eq!(joint.fem.load_face(&joint.bodies), end);
}

#[test]
fn the_tube_outside_the_bolt_circle_raises_the_added_bolt_force() {
    let mut plain = flange();
    plain.bodies[0].adjoining = None;
    plain.fem.load = lower_face();
    let without = added(&plain);
    let with = at_the_end();
    assert!(with > without, "with tube {with} N, without {without} N");
}

#[test]
fn the_load_inside_the_bolt_circle_lowers_the_added_bolt_force() {
    let mut joint = flange();
    joint.fem.load = lower_face();
    let inside = added(&joint);
    let end = at_the_end();
    assert!(inside < end, "lower face {inside} N, end {end} N");
}
