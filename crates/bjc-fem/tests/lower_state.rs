// BoltJointCheck - crates/bjc-fem/tests/lower_state.rs
// Tests of the load step under the lower working loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Two round plates with one through bolt under the loads of the case
//! file. A load ratio above zero adds a load step with the loads times
//! the ratio from the state after the preload (VDI 2230 Blatt 2:2014-12,
//! Eq. (93)). While the interface stays closed the joint answers almost
//! linearly, so F_SAu is close to the ratio times F_SAo.

use std::path::PathBuf;

use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_fem::{analyse, Options};

const RATIO: f64 = 0.5;

fn plates(ratio: f64) -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("same-mesh-light.bjc")).expect("case file");
    let mut joint = project.joint;
    joint.assembly.load_ratio = ratio;
    joint
}

#[test]
fn a_load_ratio_adds_the_lower_state() {
    let analysis = analyse(&plates(RATIO), &Options::default()).expect("result");
    let lower = analysis.lower.as_ref().expect("lower state");
    let upper = analysis.bolts[0].added;
    let found = lower.bolts[0].added;
    println!(
        "F_SAo {upper:.1} N, F_SAu {found:.1} N, M_SAo {:.1} N mm, M_SAu {:.1} N mm, {:.2} s",
        analysis.bolts[0].bending, lower.bolts[0].bending, analysis.sizes.total_seconds
    );
    assert!(upper.abs() > 1.0, "{upper}");
    let share = found / upper;
    assert!((share - RATIO).abs() < 0.1, "F_SAu / F_SAo = {share}");
    // The values with d_S in the free thread have their lower state too.
    let span = analysis.span.as_ref().expect("values with d_S");
    let [added, _] = span.lower.as_ref().expect("lower state with d_S");
    let share = added[0] / span.added[0];
    assert!(
        (share - RATIO).abs() < 0.1,
        "with d_S F_SAu / F_SAo = {share}"
    );
}

#[test]
fn without_a_load_ratio_the_preload_is_the_lower_state() {
    let analysis = analyse(&plates(0.0), &Options::default()).expect("result");
    assert!(analysis.lower.is_none());
    let span = analysis.span.as_ref().expect("values with d_S");
    assert!(span.lower.is_none());
}

/// Loads that reverse: the lower state pulls where the upper one presses,
/// and its interfaces come with it.
#[test]
fn a_negative_ratio_turns_the_loads_around() {
    let analysis = analyse(&plates(-1.0), &Options::default()).expect("result");
    let lower = analysis.lower.as_ref().expect("lower state");
    let [upper, found] = [analysis.bolts[0].added, lower.bolts[0].added];
    println!("F_SAo {upper:.1} N, F_SAu {found:.1} N");
    assert!(found * upper < 0.0, "{found} against {upper}");
    let clamp = |bolt: &bjc_fem::result::BoltResult| bolt.residual_clamp + bolt.plate_relief;
    let [before, after] = [clamp(&analysis.bolts[0]), clamp(&lower.bolts[0])];
    assert!((before - after).abs() < 1e-6 * before, "{before}, {after}");
    assert_eq!(lower.interfaces.len(), analysis.interfaces.len());
}
