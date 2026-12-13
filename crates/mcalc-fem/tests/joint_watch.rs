// MCalc - crates/mcalc-fem/tests/joint_watch.rs
// Stop signal and time limit end a calculation with a named finding;
// the same handle carries the progress of the calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The joint is the case `sleeve-joint` of tools/fem_reference with its
//! bearing diameters set to 14 mm, a small model of one bolt.

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Instant;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Limits, Options, Step, Stop};

/// Longest time until a stopped calculation has ended, in seconds.
const BOUND: f64 = 20.0;

fn sleeve_joint() -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("sleeve-joint.mcalc")).expect("case file");
    let mut joint = project.joint;
    joint.fasteners[0].head_diameter = 14.0;
    joint.fasteners[0].nut.bearing_diameter = 14.0;
    joint
}

#[test]
fn set_stop_signal_ends_the_calculation() {
    let stop = Stop::default();
    stop.store(true, Ordering::Relaxed);
    let options = Options {
        stop: Some(stop),
        ..Options::default()
    };
    let started = Instant::now();
    let finding = analyse(&sleeve_joint(), &options).expect_err("stopped");
    assert_eq!(finding.name(), "stopped");
    assert!(started.elapsed().as_secs_f64() < BOUND);
}

#[test]
fn passed_time_limit_ends_the_calculation() {
    let limits = Limits {
        seconds: 0.0,
        ..Limits::default()
    };
    let options = Options {
        limits,
        ..Options::default()
    };
    let finding = analyse(&sleeve_joint(), &options).expect_err("time limit");
    assert_eq!(finding.name(), "duration");
}

#[test]
fn unset_stop_signal_changes_nothing() {
    let options = Options {
        stop: Some(Stop::default()),
        ..Options::default()
    };
    let watched = analyse(&sleeve_joint(), &options).expect("result");
    let plain = analyse(&sleeve_joint(), &Options::default()).expect("result");
    assert_eq!(watched.bolts, plain.bolts);
}

#[test]
fn finished_calculation_leaves_its_last_step_and_round() {
    let stop = Stop::default();
    assert_eq!(stop.progress().step, Step::Mesh);
    let options = Options {
        stop: Some(stop.clone()),
        ..Options::default()
    };
    let analysis = analyse(&sleeve_joint(), &options).expect("calculated");
    let progress = stop.progress();
    assert_eq!(progress.step, Step::Span);
    assert_eq!(progress.round, 0);
    let rounds = analysis.sizes.rounds[1];
    assert!(rounds >= 1, "rounds in the load step: {rounds}");
}
