// BoltJointCheck - crates/bjc-app/src/checked.rs
// Parts of the working state: selection, confirmed outcome and file notice.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::single::diagram::{diagrams, JointDiagram};
use bjc_core::calc::{CalcError, CalcKind};
use bjc_core::model::Joint;
use bjc_core::table::ResultTable;
use bjc_core::validate::{has_errors, Issue};

/// One calculation and whether it runs on confirmation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Selection {
    pub kind: CalcKind,
    pub enabled: bool,
}

pub struct CalcRun {
    pub kind: CalcKind,
    pub outcome: Result<Vec<ResultTable>, CalcError>,
    /// Joint diagrams of the single-bolt verification.
    pub diagrams: Vec<JointDiagram>,
}

impl CalcRun {
    pub fn of(kind: CalcKind, joint: &Joint) -> CalcRun {
        CalcRun {
            kind,
            outcome: kind.run(joint),
            diagrams: match kind {
                CalcKind::SingleBolt => diagrams(joint),
                _ => Vec::new(),
            },
        }
    }
}

/// Outcome of one confirmation. It belongs to the input it was made from.
pub struct Checked {
    pub(crate) joint: Joint,
    pub(crate) selections: Vec<Selection>,
    pub(crate) fem: bool,
    pub issues: Vec<Issue>,
    pub runs: Vec<CalcRun>,
    /// The checks with the loads of the model calculation, the control of a
    /// verification with the loads of the finite element model; none where
    /// the model calculation gives no result or does not cover the joint.
    pub(crate) control: Option<Vec<ResultTable>>,
}

impl Checked {
    pub fn is_confirmed(&self) -> bool {
        !has_errors(&self.issues)
    }
}

/// Outcome of the last file action, shown in the command bar.
pub struct Notice {
    pub text: String,
    pub failed: bool,
}
