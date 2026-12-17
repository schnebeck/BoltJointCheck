// MCalc - crates/mcalc-fem/tests/slip_safety.rs
// Tests of the safety against slipping at the bolts of the model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Two round plates with one through bolt under a transverse force alone
//! hold as long as the force stays below friction times the clamp load,
//! mu_T F_KR; the safety at the bolt is that limit over the force
//! (VDI 2230 Blatt 1:2015-11, R12). The flywheel of example B3 carries a
//! torque about the bolt axis on the friction radius of its interface; the
//! guideline gives F_KQerf = 56.41 kN with r_a = 19.5 mm and S_G = 1.31.
//! The plate of `bolt-pattern` turns under an off-centre transverse force;
//! the governing bolt sits far from the point it turns about, so the
//! interface around it slips nearly as a shift, and its safety stays close
//! to friction over transverse force.

use std::path::PathBuf;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, Options};

fn load(path: &str) -> Joint {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    Project::load(&file).expect("project file").joint
}

fn plates(transverse: f64) -> Joint {
    let mut joint = load("../../tools/fem_reference/cases/same-mesh-light.mcalc");
    joint.loads[0].force = [transverse, 0.0, 0.0];
    joint
}

fn run(joint: &Joint) -> Analysis {
    let analysis = analyse(joint, &Options::default()).expect("result");
    let bolt = &analysis.bolts[0];
    println!(
        "F_KR {:.0} N, F_KQ {:.0} N, S_G {:.3}, interface {:.1} N {:.1} N mm, bolt {:.1} N {:.1} N mm",
        bolt.slip.residual,
        bolt.slip.friction_clamp,
        bolt.slip.safety,
        bolt.interface_shear,
        bolt.interface_torque,
        bolt.shear,
        bolt.torsion
    );
    analysis
}

/// mu_T F_KR of the model under a small transverse force.
fn limit() -> f64 {
    let joint = plates(100.0);
    let analysis = run(&joint);
    joint.assembly.friction_interface * analysis.bolts[0].slip.residual
}

#[test]
fn a_transverse_force_has_the_safety_of_the_friction_limit() {
    let limit = limit();
    for share in [0.5, 1.0 / 1.1] {
        let safety = run(&plates(limit * share)).bolts[0].slip.safety;
        let expected = 1.0 / share;
        assert!(
            (safety / expected - 1.0).abs() < 0.03,
            "{safety} against {expected}"
        );
    }
}

#[test]
fn the_flywheel_of_b3_holds_its_torque_as_the_guideline_says() {
    let joint = load("../../samples/vdi-2230-1-b3.mcalc");
    let analysis = run(&joint);
    let slip = analysis.bolts[0].slip;
    let required = 56_410.0;
    assert!(
        (slip.friction_clamp / required - 1.0).abs() < 0.05,
        "F_KQ {} against {required}",
        slip.friction_clamp
    );
    assert!(slip.safety > 1.2 && slip.safety < 1.4, "{}", slip.safety);
}

#[test]
fn the_governing_bolt_far_from_the_turn_slips_nearly_as_a_shift() {
    let joint = load("../../samples/bolt-pattern.mcalc");
    let analysis = run(&joint);
    let friction = joint.assembly.friction_interface;
    let least = |one: &&mcalc_fem::result::BoltResult, other: &&mcalc_fem::result::BoltResult| {
        one.slip.safety.total_cmp(&other.slip.safety)
    };
    let bolt = analysis.bolts.iter().min_by(least).expect("bolts");
    let shift = friction * bolt.slip.residual / (bolt.interface_shear + bolt.shear);
    let safety = bolt.slip.safety;
    assert!(
        (safety / shift - 1.0).abs() < 0.1,
        "{}: {safety} against {shift}",
        bolt.name
    );
}
