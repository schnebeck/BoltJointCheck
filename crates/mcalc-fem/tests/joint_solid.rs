// MCalc - crates/mcalc-fem/tests/joint_solid.rs
// Tests of the solid bolt in a joint: a bolt through two sleeves.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The joint is the case `sleeve-joint` of tools/fem_reference with the
//! bearing diameters set to 14 mm, as in `joint_sleeve`: a bolt M10
//! through two sleeves 15/11 x 20, 20 000 N preload and 5 000 N pulling
//! its ends apart.

use std::path::PathBuf;

use mcalc_core::fem::BoltModel;
use mcalc_core::fem_solid::{Bearing, ThreadDiameter};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, BoltMode, Options};

const PRELOAD: f64 = 20_000.0;
const PULL: f64 = 5_000.0;

fn sleeve_joint() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("sleeve-joint.mcalc")).expect("case file");
    let mut joint = project.joint;
    joint.fasteners[0].head_diameter = 14.0;
    joint.fasteners[0].nut.bearing_diameter = 14.0;
    joint.fem.preload = Some(PRELOAD);
    joint.fem.bolt = BoltModel::Solid;
    joint
}

fn pulled(joint: &Joint, mode: BoltMode, tie: f64) -> Analysis {
    let options = Options {
        mode,
        ends: Some(PULL),
        solid_tie: Some(tie),
        ..Options::default()
    };
    analyse(joint, &options).expect("result")
}

/// The solid bolt carries the preload through its cut and the share of
/// the pull that its resilience in the model gives it: the pull acts at
/// the bearing rings, so F_SA / F_A = delta_P / (delta_S + delta_P) with
/// the resiliences of the model. The relief of the plates makes up the
/// rest of the pull, and the centred bolt takes no bending moment. With
/// the core diameter in the free thread the bolt is softer and takes less.
#[test]
fn solid_bolt_shares_the_pull_by_its_resilience() {
    let mut joint = sleeve_joint();
    let core = pulled(&joint, BoltMode::Solid, 1.0);
    joint.fem.solid.thread = ThreadDiameter::Nominal;
    let nominal = pulled(&joint, BoltMode::Solid, 1.0);
    for analysis in [&core, &nominal] {
        let kind = &analysis.types[0];
        let factor = kind.parts_model / (kind.bolt_model + kind.parts_model);
        let share = analysis.bolts[0].added / PULL;
        println!("F_SA / F_A {share:.4}, from the resiliences {factor:.4}");
        assert!(
            (share / factor - 1.0).abs() < 0.02,
            "{share} against {factor}"
        );
    }
    assert!(core.bolts[0].added < nominal.bolts[0].added);
    let bolt = &core.bolts[0];
    assert!((bolt.preload - PRELOAD).abs() < 1e-9);
    let relief = PULL - bolt.added;
    assert!(
        (bolt.plate_relief - relief).abs() < 0.01 * PULL,
        "{}",
        bolt.plate_relief
    );
    assert!(bolt.bending < 1e-3 * PULL, "{}", bolt.bending);
}

/// The springs that tie the bolt to the plates add little compliance:
/// ten times stiffer springs change delta_S of the model by less than
/// 1.5 %. Measured: 0.7 %.
#[test]
fn tie_springs_add_no_visible_compliance() {
    let joint = sleeve_joint();
    let soft = pulled(&joint, BoltMode::Solid, 1.0).types[0].bolt_model;
    let stiff = pulled(&joint, BoltMode::Solid, 10.0).types[0].bolt_model;
    println!("delta_S: tie 1 {soft:.5e}, tie 10 {stiff:.5e} mm/N");
    assert!(
        (soft / stiff - 1.0).abs() < 1.5e-2,
        "{soft} against {stiff}"
    );
}

/// With contact under head and nut the pressed bearings neither open nor
/// slide under the pull, so the bolt takes the share it takes when they
/// are bonded.
#[test]
fn bearing_contact_keeps_the_share_of_bonded_bearings() {
    let mut joint = sleeve_joint();
    let bonded = pulled(&joint, BoltMode::Solid, 1.0);
    joint.fem.solid.bearing = Bearing::Contact;
    let contact = pulled(&joint, BoltMode::Solid, 1.0);
    let [first, second] = [&bonded, &contact].map(|analysis| analysis.bolts[0].added);
    println!("F_SA bonded {first:.1} N, contact {second:.1} N");
    assert!(
        (second / first - 1.0).abs() < 0.03,
        "{second} against {first}"
    );
    assert!((contact.bolts[0].preload - PRELOAD).abs() < 1e-9);
}
