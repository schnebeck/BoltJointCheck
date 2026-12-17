// MCalc - crates/mcalc-fem/tests/joint_friction.rs
// Coulomb friction in the interface against its closed forms.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The joint is the case `sleeve-joint` of tools/fem_reference: a bolt M10
//! through two sleeves 15/11 x 20 with 20 000 N preload and an interface
//! friction of 0.12. A transverse force in the plane of the interface
//! shears the joint without tilting it. Below friction times clamp force
//! interface and bolt share the force elastically; beyond it the
//! interface carries friction times clamp force and the bolt the rest.

use std::path::PathBuf;

use mcalc_core::model::{Joint, Load};
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, Friction, Options};

const PRELOAD: f64 = 20_000.0;

fn sleeve_joint(shear: f64) -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("sleeve-joint.mcalc")).expect("case file");
    let mut joint = project.joint;
    joint.fasteners[0].head_diameter = 14.0;
    joint.fasteners[0].nut.bearing_diameter = 14.0;
    joint.fem.preload = Some(PRELOAD);
    joint.loads.clear();
    if shear != 0.0 {
        joint.loads.push(Load {
            name: "Q".to_string(),
            point: [0.0; 3],
            force: [shear, 0.0, 0.0],
            moment: [0.0; 3],
            plate_pressure: false,
        });
    }
    joint
}

fn sheared(shear: f64, friction: Friction) -> Analysis {
    let options = Options {
        friction,
        ..Options::default()
    };
    let analysis = analyse(&sleeve_joint(shear), &options).expect("result");
    let face = analysis.interfaces[0];
    let bolt = &analysis.bolts[0];
    println!(
        "{shear} N, {friction:?}: friction {:.1} N, clamp {:.1} N, S_G {:.3}, bolt shear {:.1} N, F_SA {:.1} N, rounds {:?}",
        face.friction_force,
        face.clamp,
        bolt.slip.safety,
        bolt.shear,
        bolt.added,
        analysis.sizes.rounds
    );
    analysis
}

/// Interface and bolt share a small shear force as they do in a sticking
/// joint: the bolt lies beside the sleeves and takes its elastic share.
#[test]
fn shear_below_the_limit_is_shared_as_in_a_sticking_joint() {
    let shear = 1_000.0;
    let sliding = sheared(shear, Friction::Joint);
    let stuck = sheared(shear, Friction::Sticking);
    let carried = sliding.interfaces[0].friction_force;
    let held = stuck.interfaces[0].friction_force;
    assert!(
        (carried / held - 1.0).abs() < 0.01,
        "{carried} against {held}"
    );
    let whole = carried + sliding.bolts[0].shear;
    assert!((whole / shear - 1.0).abs() < 1e-3, "{whole}");
    assert!(carried < sliding.friction * sliding.interfaces[0].clamp);
}

#[test]
fn shear_beyond_the_limit_slides_at_coulombs_limit() {
    let shear = 6_000.0;
    let analysis = sheared(shear, Friction::Joint);
    let face = analysis.interfaces[0];
    let limit = analysis.friction * face.clamp;
    let safety = analysis.bolts[0].slip.safety;
    assert!(
        (safety / (limit / shear) - 1.0).abs() < 0.01,
        "{safety} against {}",
        limit / shear
    );
    assert!(
        (face.friction_force / limit - 1.0).abs() < 0.01,
        "{} against {limit}",
        face.friction_force
    );
    let rest = shear - face.friction_force;
    let found = analysis.bolts[0].shear;
    assert!((found / rest - 1.0).abs() < 0.01, "{found} against {rest}");
}

#[test]
fn very_large_friction_gives_the_sticking_result() {
    let shear = 6_000.0;
    let held = sheared(shear, Friction::Given(1e9));
    let stuck = sheared(shear, Friction::Sticking);
    let (held, stuck) = (&held.bolts[0], &stuck.bolts[0]);
    assert!((held.added - stuck.added).abs() < 1e-6 * PRELOAD);
    assert!((held.shear - stuck.shear).abs() < 1e-6 * shear);
    assert!((held.bending - stuck.bending).abs() < 1e-6 * stuck.bending.abs().max(1.0));
}

#[test]
fn without_friction_the_bolt_carries_the_shear() {
    let shear = 1_000.0;
    let analysis = sheared(shear, Friction::Given(0.0));
    assert!(analysis.interfaces[0].friction_force < 0.01 * shear);
    let found = analysis.bolts[0].shear;
    assert!((found / shear - 1.0).abs() < 0.01, "{found}");
}

#[test]
fn without_loads_the_bolt_keeps_its_preload() {
    let analysis = sheared(0.0, Friction::Joint);
    let face = analysis.interfaces[0];
    assert!(analysis.bolts[0].added.abs() < 1e-6 * PRELOAD);
    assert!((face.clamp / PRELOAD - 1.0).abs() < 1e-6, "{}", face.clamp);
    assert!(face.friction_force < 1e-6 * PRELOAD);
}
