// MCalc - crates/mcalc-fem/tests/raised_slip.rs
// Tests of the load step with the loads times S_G,erf.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Two round plates with one through bolt under a transverse force alone.
//! The interface slides as a whole once the force passes friction times
//! the clamp load, mu_T F_V (VDI 2230 Blatt 2:2014-12, 7.4, R12). A force
//! of half that holds under 1.2 times the force as well; a force of
//! mu_T F_V / 1.1 holds under the working load but not under 1.2 times it.

use std::path::PathBuf;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, Options};

const WHOLE: f64 = 0.999;

fn plates(transverse: f64) -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("same-mesh-light.mcalc")).expect("case file");
    let mut joint = project.joint;
    joint.loads[0].force = [transverse, 0.0, 0.0];
    joint.assembly.slip_required = 1.2;
    joint
}

fn run(joint: &Joint) -> Analysis {
    analyse(joint, &Options::default()).expect("result")
}

fn show(analysis: &Analysis) {
    let face = &analysis.interfaces[0];
    println!(
        "F_V {:.0} N, sliding {:.3} under load, raised {:?}, {:.2} s",
        analysis.types[0].preload,
        face.sliding_share,
        analysis.raised,
        analysis.sizes.total_seconds
    );
}

/// mu_T F_V of the model, from a run under a small transverse force.
fn limit() -> f64 {
    let joint = plates(100.0);
    let analysis = run(&joint);
    joint.assembly.friction_interface * analysis.types[0].preload
}

#[test]
fn half_the_friction_limit_holds_under_the_raised_load() {
    let analysis = run(&plates(limit() / 2.0));
    show(&analysis);
    let raised = analysis.raised.expect("raised step");
    assert_eq!(raised.scale, 1.2);
    let share = raised.sliding_share.expect("settled");
    assert!(share < WHOLE, "{share}");
}

#[test]
fn close_to_the_friction_limit_slides_under_the_raised_load() {
    let analysis = run(&plates(limit() / 1.1));
    show(&analysis);
    assert!(analysis.interfaces[0].sliding_share < WHOLE);
    let raised = analysis.raised.expect("raised step");
    if let Some(share) = raised.sliding_share {
        assert!(share >= WHOLE, "{share}");
    }
}

#[test]
fn an_axial_load_alone_runs_no_raised_step() {
    let mut joint = plates(0.0);
    joint.loads[0].force = [0.0, 5000.0, 0.0];
    assert!(run(&joint).raised.is_none());
}
