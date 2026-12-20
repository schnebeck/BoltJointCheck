// BoltJointCheck - crates/bjc-app/src/session_fem.rs
// The finite element calculations of a session.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A session holds one calculation for the result on view and the runs that
//! back it up, see `evidence`.

use bjc_core::calc::CalcKind;

use crate::checked::{Checked, Selection};
use crate::session::Session;

impl Session {
    /// Whether the single-bolt verification is asked for.
    pub fn verifies(&self) -> bool {
        let single = |selection: &&Selection| selection.kind == CalcKind::SingleBolt;
        self.selections
            .iter()
            .find(single)
            .is_some_and(|selection| selection.enabled)
    }

    /// Takes the answers of the finite element workers and starts the runs
    /// that back up a finished result. Returns true when something changed.
    pub fn poll(&mut self) -> bool {
        let answered = self.fem.poll() | self.evidence.poll();
        let confirmed = self.checked.as_ref().is_some_and(Checked::is_confirmed);
        let ready = confirmed && self.verifies() && self.fem.analysis().is_some();
        self.evidence.follow(&self.joint, ready);
        answered
    }

    /// True while a finite element calculation is at work.
    pub fn computes(&self) -> bool {
        self.fem.waits() || self.evidence.waits()
    }

    /// Stops the finite element calculations.
    pub fn cancel(&mut self) {
        self.fem.cancel();
        self.evidence.cancel();
    }
}
