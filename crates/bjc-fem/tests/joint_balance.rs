// BoltJointCheck - crates/bjc-fem/tests/joint_balance.rs
// The results of the samples carry the loads of their input.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use bjc_core::fem::BoltModel;
use bjc_core::project::Project;
use bjc_fem::{analyse, BoltMode, Options};

/// Largest relative difference of force and moment at the cut.
const ALLOWED: f64 = 0.02;

fn check(name: &str, mode: BoltMode) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let mut joint = Project::load(&root.join(name)).expect("sample").joint;
    if mode == BoltMode::Solid {
        joint.fem.bolt = BoltModel::Solid;
    }
    let options = Options {
        mode,
        ..Options::default()
    };
    let found = analyse(&joint, &options).expect("result").balance;
    let found = found.expect("a cut between the held and the loaded body");
    println!("{name} {mode:?}: {found:?}");
    assert!(found.deviation < ALLOWED, "{name}: {}", found.deviation);
}

#[test]
fn a_tilting_moment_is_carried() {
    check("flange-circle.bjc", BoltMode::Guideline);
}

#[test]
fn a_tilting_moment_is_carried_beside_a_seal() {
    check("flange-groove.bjc", BoltMode::Guideline);
}

#[test]
fn transverse_and_axial_loads_are_carried() {
    check("bolt-pattern.bjc", BoltMode::Guideline);
}

#[test]
fn a_torque_is_carried() {
    check("vdi-2230-1-b3.bjc", BoltMode::Guideline);
}

#[test]
fn loads_on_countersunk_bolts_are_carried() {
    check("countersunk-cover.bjc", BoltMode::Guideline);
}

#[test]
fn solid_bolts_carry_their_part() {
    check("bolt-pattern.bjc", BoltMode::Solid);
}
