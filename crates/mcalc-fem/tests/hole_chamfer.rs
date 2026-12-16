// MCalc - crates/mcalc-fem/tests/hole_chamfer.rs
// A chamfer at the hole moves the bearing of head and nut outwards.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The sample `bolt-pattern` on the fine mesh, through bolts M12 in holes
//! of 13.5 mm with d_W = 16.6 mm, gets a chamfer of d_ha = 15 mm at the
//! holes. The coarse mesh divides the hole into too few sides to leave
//! room for a ring at d_ha and keeps the whole bearing. Head and nut bear
//! on the ring from d_ha to d_W, away from the free edge of the hole that
//! gives way most under the bearing pressure: the plates of the model
//! come out stiffer, the support that VDI 2230 Blatt 1, 5.5.4, credits to
//! chamfers for the limiting surface pressure. The bolt keeps its clamp
//! length and its resilience.

use std::path::PathBuf;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, Options};

/// Diameter d_ha of the chamfer in mm.
const CHAMFER: f64 = 15.0;

fn sample() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join("bolt-pattern.mcalc")).expect("sample");
    let mut joint = project.joint;
    joint.fem.mesh = mcalc_core::fem::MeshLevel::Fine;
    joint
}

fn run(joint: &Joint) -> Analysis {
    analyse(joint, &Options::default()).unwrap_or_else(|finding| panic!("{finding:?}"))
}

#[test]
fn the_chamfer_keeps_the_bearing_off_the_edge_of_the_hole() {
    let bare = sample();
    let mut joint = bare.clone();
    joint.fasteners[0].chamfer = Some(CHAMFER);
    let with = run(&joint);
    let without = run(&bare);
    let [with, without] = [&with.types[0], &without.types[0]];
    println!(
        "delta_P {:.4e} / {:.4e} mm/N, Blatt 1 {:.4e} / {:.4e} mm/N (with / without the chamfer)",
        with.parts_model, without.parts_model, with.parts_guideline, without.parts_guideline
    );
    assert!((with.bolt_model / without.bolt_model - 1.0).abs() < 1e-9);
    assert!(with.parts_model > 0.0 && with.parts_model < without.parts_model);
}
