// BoltJointCheck - crates/bjc-app/tests/fem_common/mod.rs
// Solvers and helpers for the tests of the finite element worker.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(dead_code)]

use std::thread::sleep;
use std::time::{Duration, Instant};

use bjc_app::fem_run::{FemRun, Solver};
use bjc_core::model::Joint;
use bjc_fem::balance::Balance;
use bjc_fem::result::{Analysis, BoltResult, InterfaceResult, Sizes, Sliding, SlipAt};
use bjc_fem::{BoltMode, Finding, Stop};

pub const WAIT_LIMIT: Duration = Duration::from_secs(20);
pub const STEP: Duration = Duration::from_millis(5);

/// A result that names its joint: the node count is the thickness of the
/// first body.
pub fn quick(joint: &Joint, _: &Stop) -> Result<Analysis, Finding> {
    let sizes = Sizes {
        nodes: joint.bodies[0].thickness as usize,
        ..Sizes::default()
    };
    let bolt = BoltResult {
        name: "S1".to_string(),
        fastener: 0,
        preload: 10_000.0,
        force: 10_400.0,
        added: 400.0,
        bending: 700.0,
        bending_mid: 700.0,
        bending_preload: 0.0,
        shear: 20.0,
        residual_clamp: 5000.0,
        plate_relief: 100.0,
        interface_shear: 50.0,
        interface_torque: 0.0,
        torsion: 0.0,
        slip: SlipAt {
            friction_clamp: 500.0,
            residual: 5000.0,
            safety: 10.0,
        },
    };
    let face = InterfaceResult {
        bodies: [0, 1],
        clamp: 9_000.0,
        open_share: 0.4,
        pressure_max: 80.0,
        friction_force: 150.0,
        clamp_preload: 10_000.0,
        open_share_preload: 0.0,
        opened_share: 0.4,
    };
    Ok(Analysis {
        mode: BoltMode::Guideline,
        sliding: Sliding::Followed,
        friction: 0.1,
        bolts: vec![bolt],
        interfaces: vec![face],
        types: Vec::new(),
        rings: Vec::new(),
        sizes,
        span: None,
        lower: None,
        wedges: Vec::new(),
        surface: Default::default(),
        balance: Some(Balance {
            interface: 0,
            applied: [0.0; 6],
            carried: [0.0; 6],
            deviation: 0.0,
        }),
        seals: Vec::new(),
    })
}

pub fn slow(joint: &Joint, stop: &Stop) -> Result<Analysis, Finding> {
    sleep(Duration::from_millis(150));
    quick(joint, stop)
}

/// Polls until the worker has answered; the wait is bounded.
pub fn settle(run: &mut FemRun) {
    let started = Instant::now();
    while !run.poll() {
        assert!(started.elapsed() < WAIT_LIMIT, "no answer of the worker");
        sleep(STEP);
    }
}

pub fn enabled(solver: Solver) -> FemRun {
    let mut run = FemRun::with_solver(solver);
    run.enabled = true;
    run
}

pub fn thicker(joint: &Joint) -> Joint {
    let mut changed = joint.clone();
    changed.bodies[0].thickness += 7.0;
    changed
}
