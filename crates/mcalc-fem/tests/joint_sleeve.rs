// MCalc - crates/mcalc-fem/tests/joint_sleeve.rs
// Tests of the joint model at a concentric bolt through two sleeves.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The joint is the case `sleeve-joint` of tools/fem_reference: a bolt M10
//! through two sleeves 15/11 x 20 with 20 000 N preload and 5 000 N pulling
//! its ends apart. Its bearing diameter of 16 mm lies outside the sleeve and
//! the mesher takes no bearing ring that an outline cuts, so the test sets
//! the bearing diameters to 14 mm and compares with the guideline values of
//! that joint.

use std::path::PathBuf;

use mcalc_core::calc::single::point::point;
use mcalc_core::fem::HeadCoupling;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, BoltMode, Options};

const PRELOAD: f64 = 20_000.0;
const PULL: f64 = 5_000.0;

fn sleeve_joint() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("sleeve-joint.mcalc")).expect("case file");
    let mut joint = project.joint;
    joint.fasteners[0].head_diameter = 14.0;
    joint.fasteners[0].nut.bearing_diameter = 14.0;
    joint.fem.preload = Some(PRELOAD);
    joint
}

fn share(joint: &Joint, mode: BoltMode) -> f64 {
    let options = Options {
        mode,
        ends: Some(PULL),
        ..Options::default()
    };
    let analysis = analyse(joint, &options).expect("result");
    let bolt = &analysis.bolts[0];
    assert!((bolt.preload - PRELOAD).abs() < 1e-9);
    assert_eq!(analysis.interfaces[0].open_share, 0.0);
    // The one bolt owns the whole interface. The pull at the bolt ends
    // relieves the plates by F_PA = F_A - F_SA.
    let clamp = analysis.interfaces[0].clamp;
    assert!((bolt.residual_clamp - clamp).abs() < 1e-9 * clamp);
    let relief = PULL - bolt.added;
    assert!(
        (bolt.plate_relief - relief).abs() < 0.01 * PULL,
        "{} against {relief}",
        bolt.plate_relief
    );
    println!(
        "{mode:?}: F_SA / F_A = {:.4}, parts {:.4e} (guideline {:.4e})",
        bolt.added / PULL,
        analysis.types[0].parts_model,
        analysis.types[0].parts_guideline
    );
    bolt.added / PULL
}

/// With the bolt resilience of the guideline the additional bolt force
/// follows the load factor Phi_K = delta_P / (delta_S + delta_P) of VDI
/// 2230 Blatt 1 for a load under the head. Measured deviation: -1.2 %,
/// with delta_P of the model 2.0 % below the one of the guideline.
#[test]
fn guideline_bolt_follows_the_load_factor() {
    let joint = sleeve_joint();
    let known = point(&joint, 0).expect("bolting point").resilience;
    let factor = known.parts / (known.bolt + known.parts);
    let found = share(&joint, BoltMode::Guideline);
    assert!(
        (found / factor - 1.0).abs() < 0.015,
        "{found} against {factor}"
    );
}

/// With the plain cylinder as bolt the model meets the solid model of the
/// reference tool, which found 2399.6 N of 5000 N (0.480) with a bearing
/// diameter of 16 mm. Measured deviation: +0.4 %.
#[test]
fn cylinder_bolt_meets_the_solid_reference() {
    let found = share(&sleeve_joint(), BoltMode::Cylinder);
    assert!((found / 0.480 - 1.0).abs() < 0.02, "{found}");
}

/// The rigid coupling of the project settings reaches the model: the
/// bearing ring under the head stays plane, so the plates are stiffer
/// than with the distributing coupling. Measured: delta_P 1.3 % lower,
/// 2.3122e-6 against 2.3425e-6 mm/N.
#[test]
fn rigid_head_coupling_stiffens_the_plates() {
    let mut joint = sleeve_joint();
    let plates = |joint: &Joint| {
        let options = Options {
            ends: Some(PULL),
            ..Options::default()
        };
        let analysis = analyse(joint, &options).expect("result");
        analysis.types[0].parts_model
    };
    let spread = plates(&joint);
    joint.fem.coupling = HeadCoupling::Rigid;
    let rigid = plates(&joint);
    println!("delta_P: distributing {spread:.4e}, rigid {rigid:.4e} mm/N");
    let ratio = rigid / spread;
    assert!((ratio - 0.987).abs() < 0.004, "{rigid} against {spread}");
}
