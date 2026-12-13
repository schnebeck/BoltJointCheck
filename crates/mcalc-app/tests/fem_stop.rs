// MCalc - crates/mcalc-app/tests/fem_stop.rs
// Tests for stopping the worker of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use std::sync::atomic::Ordering;
use std::thread::sleep;
use std::time::Instant;

use fem_common::{enabled, quick, settle, thicker, STEP};
use mcalc_app::fem_run::State;
use mcalc_core::model::Joint;
use mcalc_fem::result::Analysis;
use mcalc_fem::{Finding, Stop};

/// Rounds of the solver that heeds the stop signal; together 0.4 s.
const ROUNDS: usize = 80;

/// Works for a bounded time like the kernel: it looks at the stop signal
/// in every round and ends with the kernel's finding once it is set.
fn heeding(joint: &Joint, stop: &Stop) -> Result<Analysis, Finding> {
    for _ in 0..ROUNDS {
        if stop.load(Ordering::Relaxed) {
            return Err(Finding::Stopped);
        }
        sleep(STEP);
    }
    quick(joint, stop)
}

#[test]
fn changed_input_stops_the_worker_within_a_round() {
    let joint = Joint::example();
    let mut run = enabled(heeding);
    run.request(&joint, false);
    let started = Instant::now();
    run.sync(&thicker(&joint));
    settle(&mut run);
    assert!(
        started.elapsed() < STEP * (ROUNDS as u32) / 2,
        "not stopped"
    );
    assert!(matches!(run.state(), State::Idle));
}

#[test]
fn stopped_worker_never_answers_a_later_request() {
    let joint = Joint::example();
    let mut run = enabled(heeding);
    run.request(&joint, false);
    run.sync(&thicker(&joint));
    run.request(&joint, false);
    settle(&mut run);
    assert!(run.waits(), "the stopped worker has no result");
    settle(&mut run);
    let analysis = run.analysis().expect("result of the fresh worker");
    assert_eq!(analysis.sizes.nodes, joint.bodies[0].thickness as usize);
}
