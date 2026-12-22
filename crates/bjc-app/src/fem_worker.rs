// BoltJointCheck - crates/bjc-app/src/fem_worker.rs
// What a worker of the finite element calculation does with a joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::panic::{catch_unwind, AssertUnwindSafe};

use bjc_core::fem::BoltModel;
use bjc_core::model::Joint;
use bjc_fem::{analyse, Analysis, BoltMode, Finding, Options, Stop};

use crate::fem_run::{Failure, Outcome, Solver};

/// The calculation with the settings of the joint.
pub(crate) fn guideline(joint: &Joint, stop: &Stop) -> Result<Analysis, Finding> {
    let mode = match joint.fem.bolt {
        BoltModel::Guideline => BoltMode::Guideline,
        BoltModel::Cylinder => BoltMode::CylinderEnds,
        BoltModel::Solid => BoltMode::Solid,
    };
    let options = Options {
        mode,
        stop: Some(stop.clone()),
        ..Options::default()
    };
    analyse(joint, &options)
}

/// Runs the solver; a panic in it ends as a failure.
pub(crate) fn work(solver: Solver, joint: &Joint, stop: &Stop) -> Outcome {
    let caught = catch_unwind(AssertUnwindSafe(|| solver(joint, stop)));
    match caught {
        Ok(Ok(analysis)) => Ok(Box::new(analysis)),
        Ok(Err(finding)) => Err(Failure::Finding(finding)),
        Err(_) => Err(Failure::Worker),
    }
}
