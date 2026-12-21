// BoltJointCheck - crates/bjc-app/tests/fem_reversal.rs
// Loads that reverse in the FE model: the verification takes the worse state.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! At a load ratio of -1 a joint and its twin with all loads turned around
//! are the same case. The upper state of the one is the lower state of the
//! other, so the verification has to agree although the model delivers the
//! states in the other order.

use std::path::PathBuf;

use bjc_app::fem_verify::supplied;
use bjc_core::calc::single::{verify_supplied, Verification};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_fem::{analyse, Options};

/// Both runs settle the contact on their own; the steps stop at 1 % change.
const BAND: f64 = 0.02;

fn plates() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("same-mesh-light.bjc")).expect("case file");
    let mut joint = project.joint;
    joint.assembly.load_ratio = -1.0;
    joint
}

fn result(joint: &Joint) -> Verification {
    let analysis = analyse(joint, &Options::default()).expect("result");
    let (kind, loads) = supplied(joint, &analysis).remove(0);
    let single: Vec<f64> = analysis
        .bolts
        .iter()
        .map(|bolt| bolt.residual_clamp)
        .collect();
    let clamps = loads.clamps.as_ref().expect("clamp loads");
    for (clamp, upper) in clamps.iter().zip(single) {
        assert!(clamp.residual <= upper);
    }
    verify_supplied(joint, kind, &loads).expect("verification")
}

fn near(name: &str, first: f64, second: f64) {
    println!("{name}: {first:.4} and {second:.4}");
    assert!((first - second).abs() <= BAND * first.abs().max(second.abs()));
}

#[test]
fn both_directions_of_a_reversing_load_give_one_verification() {
    let joint = plates();
    let mut twin = joint.clone();
    for load in &mut twin.loads {
        load.force = load.force.map(|part| -part);
        load.moment = load.moment.map(|part| -part);
    }
    let [one, other] = [&joint, &twin].map(result);
    let [first, second] = [&one.checks, &other.checks];
    assert!(first.amplitude > 0.0);
    near("sigma_a", first.amplitude, second.amplitude);
    near("S_F", first.yield_safety, second.yield_safety);
    near("S_p", first.pressure_safety, second.pressure_safety);
    let residual = |found: &Verification| found.taken.and_then(|taken| taken.residual);
    let [first, second] = [residual(&one), residual(&other)].map(|found| found.expect("F_KR").1);
    near("F_KRmin", first, second);
}
