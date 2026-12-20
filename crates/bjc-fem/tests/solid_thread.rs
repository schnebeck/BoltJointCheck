// BoltJointCheck - crates/bjc-fem/tests/solid_thread.rs
// The solid bolt meets delta_S of Blatt 1 with the resilience of its thread turns.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The cases `solid-plates` (M12 through bolt with nut) and
//! `tapped-plates` (M12 in a tapped thread) of tools/fem_reference on the
//! coarse mesh. Blatt 2, 7.3.1.3, takes the resilience of the engaged
//! thread from Blatt 1. With it the solid bolt meets delta_S of Blatt 1
//! within `BAND`; measured: +1.3 % with the nut, +3.7 % in the tapped
//! thread. With the thread merged it lies 7 % and 18 % under Blatt 1.

use std::path::PathBuf;

use bjc_core::fem::MeshLevel;
use bjc_core::project::Project;
use bjc_fem::{analyse, BoltMode, Options};

/// Largest deviation of delta_S of the model from Blatt 1.
const BAND: f64 = 0.05;
/// Least shortfall of the bolt with the thread merged.
const MERGED: f64 = 0.05;

fn deviation(case: &str, bare_thread: bool) -> f64 {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let mut joint = Project::load(&folder.join(format!("{case}.bjc")))
        .expect("case file")
        .joint;
    joint.fem.mesh = MeshLevel::Coarse;
    let options = Options {
        mode: BoltMode::Solid,
        bare_thread,
        ..Options::default()
    };
    let analysis = analyse(&joint, &options).unwrap_or_else(|finding| panic!("{finding:?}"));
    let kind = &analysis.types[0];
    let share = kind.bolt_model / kind.bolt_guideline - 1.0;
    println!(
        "{case}, thread merged {bare_thread}: delta_S {:.4e} against {:.4e} mm/N ({:+.1} %)",
        kind.bolt_model,
        kind.bolt_guideline,
        100.0 * share
    );
    share
}

#[test]
fn the_thread_turns_bring_the_solid_bolt_to_blatt_1() {
    for case in ["solid-plates", "tapped-plates"] {
        let calibrated = deviation(case, false);
        assert!(calibrated.abs() < BAND, "{case} {calibrated:+.3}");
        let merged = deviation(case, true);
        assert!(merged < -MERGED, "{case} {merged:+.3}");
    }
}
