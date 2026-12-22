// BoltJointCheck - crates/bjc-app/src/evidence.rs
// Further finite element runs that show what the result rests on.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A joint outside the model calculation has no control of its finite
//! element results. Once its result is there, two more calculations follow
//! in the background, one after the other: the same joint with the other
//! mesh, and the comparison case that the model calculation covers (see
//! `reference_case`). The result itself is on view meanwhile. `proofs`
//! reads what they show.

use bjc_core::coverage::covered;
use bjc_core::fem::MeshLevel;
use bjc_core::model::Joint;
use bjc_core::reference_case::reference_case;
use serde::{Deserialize, Serialize};

use crate::fem_run::{FemRun, Outcome, Solver, State};

/// How far the runs for a joint are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Mesh,
    Case,
}

/// The joint whose result the runs back up.
struct Asked {
    joint: Joint,
    /// The model calculation covers the joint; no run is needed.
    covered: bool,
    stage: Stage,
    /// Pull on each bolt of the comparison case; none without a case.
    pull: Option<f64>,
}

/// The answers of the runs, for a file that keeps them; none for a run
/// that did not end.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Backing {
    pub mesh: Option<Outcome>,
    pub case: Option<Outcome>,
}

#[derive(Default)]
pub struct Evidence {
    mesh: FemRun,
    case: FemRun,
    asked: Option<Asked>,
}

fn other(level: MeshLevel) -> MeshLevel {
    match level {
        MeshLevel::Coarse => MeshLevel::Fine,
        MeshLevel::Fine => MeshLevel::Coarse,
    }
}

/// The joint with the other mesh.
fn twin(joint: &Joint) -> Joint {
    let mut twin = joint.clone();
    twin.fem.mesh = other(joint.fem.mesh);
    twin
}

impl Evidence {
    pub fn with_solver(solver: Solver) -> Evidence {
        Evidence {
            mesh: FemRun::with_solver(solver),
            case: FemRun::with_solver(solver),
            asked: None,
        }
    }

    /// Drops all runs and their results.
    pub fn clear(&mut self) {
        self.asked = None;
        self.mesh.clear();
        self.case.clear();
    }

    /// Stops the runs; what they would show stays missing.
    pub fn cancel(&mut self) {
        if let Some(asked) = &mut self.asked {
            asked.stage = Stage::Case;
        }
        self.mesh.cancel();
        self.case.cancel();
    }

    /// Starts the next run for `joint`. `ready` says that its result is
    /// there and asks for evidence.
    pub fn follow(&mut self, joint: &Joint, ready: bool) {
        let current = self.asked.as_ref().is_some_and(|held| held.joint == *joint);
        if !ready || !current {
            self.clear();
        }
        if !ready {
            return;
        }
        let Some(asked) = &mut self.asked else {
            self.begin(joint);
            return;
        };
        if asked.covered || asked.stage == Stage::Case || self.mesh.waits() {
            return;
        }
        asked.stage = Stage::Case;
        if let Some(case) = reference_case(joint) {
            self.case.request(&case.joint, false);
        }
    }

    /// Notes which runs the joint needs; true when it needs some.
    fn ask(&mut self, joint: &Joint) -> bool {
        let covered = covered(joint);
        // The case is known before it runs, so that a cancelled run is not
        // taken for a joint without one.
        let case = (!covered).then(|| reference_case(joint)).flatten();
        self.asked = Some(Asked {
            joint: joint.clone(),
            covered,
            stage: Stage::Mesh,
            pull: case.map(|case| case.pull),
        });
        !covered
    }

    fn begin(&mut self, joint: &Joint) {
        if self.ask(joint) {
            self.mesh.request(&twin(joint), false);
        }
    }

    /// The answers that are there.
    pub fn backing(&self) -> Backing {
        Backing {
            mesh: self.mesh.outcome().cloned(),
            case: self.case.outcome().cloned(),
        }
    }

    /// Takes kept answers for `joint` in place of the runs. A missing one
    /// stays missing.
    pub fn hold(&mut self, joint: &Joint, backing: Backing) {
        self.clear();
        if !self.ask(joint) {
            return;
        }
        if let Some(asked) = &mut self.asked {
            asked.stage = Stage::Case;
        }
        if let Some(outcome) = backing.mesh {
            self.mesh.hold(&twin(joint), outcome);
        }
        if let (Some(outcome), Some(case)) = (backing.case, reference_case(joint)) {
            self.case.hold(&case.joint, outcome);
        }
    }

    /// Takes the answer of a worker. Returns true when the state changed.
    pub fn poll(&mut self) -> bool {
        self.mesh.poll() | self.case.poll()
    }

    /// True while a run is at work.
    pub fn waits(&self) -> bool {
        self.mesh.waits() || self.case.waits()
    }

    /// True until every run has ended.
    pub fn is_open(&self) -> bool {
        let Some(asked) = &self.asked else {
            return true;
        };
        !asked.covered && (asked.stage == Stage::Mesh || self.waits())
    }

    /// The run with the other mesh.
    pub fn mesh(&self) -> State<'_> {
        self.mesh.state()
    }

    /// The run of the comparison case and the pull on each of its bolts;
    /// none without a comparison case.
    pub fn case(&self) -> Option<(State<'_>, f64)> {
        let pull = self.asked.as_ref()?.pull?;
        Some((self.case.state(), pull))
    }
}
