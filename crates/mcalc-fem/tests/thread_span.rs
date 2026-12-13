// MCalc - crates/mcalc-fem/tests/thread_span.rs
// Tests of the bolt loads with the stress diameter in the free thread.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Two round plates with one through bolt threaded over the whole clamp
//! length, tilted by a moment about x: the interface carries the moment
//! and the bolt bends with the plates.
//! With d_S in the free thread the bolt is stiffer in bending and takes
//! more of the moment.

use std::path::PathBuf;

use mcalc_core::fem::BoltModel;
use mcalc_core::fem_solid::ThreadDiameter;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, BoltMode, Options};

const MOMENT: f64 = 40_000.0;

fn tilted() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("same-mesh-light.mcalc")).expect("case file");
    let mut joint = project.joint;
    joint.loads[0].force = [0.0; 3];
    joint.loads[0].moment = [MOMENT, 0.0, 0.0];
    joint.fasteners[0].shank_length = 0.0;
    joint
}

fn run(joint: &Joint, mode: BoltMode) -> Analysis {
    let options = Options {
        mode,
        ..Options::default()
    };
    analyse(joint, &options).expect("result")
}

fn check_bending(analysis: &Analysis) {
    let span = analysis.span.as_ref().expect("values with d_S");
    let bending = analysis.bolts[0].bending;
    println!(
        "M_SA d_3 {bending:.1} N mm, d_S {:.1} N mm; F_SA d_3 {:.1} N, d_S {:.1} N; {} pairs change, {:.3} s",
        span.bending[0], analysis.bolts[0].added, span.added[0], span.changed, span.seconds
    );
    assert!(bending > 1.0, "{bending}");
    assert!(
        span.bending[0] > 1.02 * bending,
        "{} against {bending}",
        span.bending[0]
    );
}

#[test]
fn chain_with_stress_diameter_takes_more_bending() {
    check_bending(&run(&tilted(), BoltMode::Guideline));
}

#[test]
fn solid_with_stress_diameter_takes_more_bending() {
    let mut joint = tilted();
    joint.fem.bolt = BoltModel::Solid;
    check_bending(&run(&joint, BoltMode::Solid));
    joint.fem.solid.thread = ThreadDiameter::Nominal;
    let nominal = run(&joint, BoltMode::Solid);
    assert!(nominal.span.is_none());
}

#[test]
fn cylinder_has_no_values_with_stress_diameter() {
    let analysis = run(&tilted(), BoltMode::CylinderEnds);
    assert!(analysis.span.is_none());
}
