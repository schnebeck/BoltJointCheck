// BoltJointCheck - crates/bjc-core/src/endurance.rs
// Fatigue strength of the bolt thread: rolled before or after heat treatment, load cycles.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.5.3, Eq. (170) to (174), (R9/5)
//! and (R9/6).
//!
//! The fatigue limits hold from N_D = 2 10^6 load cycles on. A joint that
//! sees fewer cycles N_Z, more than 10^4, may be designed for finite life.

use serde::{Deserialize, Serialize};

/// Number of load cycles N_D from which the fatigue limits hold.
pub const ENDURANCE_CYCLES: f64 = 2.0e6;
/// Number of load cycles above which finite life may be counted.
pub const FEWEST_CYCLES: f64 = 1.0e4;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Endurance {
    /// The thread is rolled after heat treatment (SG); otherwise before
    /// it (SV).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rolled_after: bool,
    /// Number of load cycles N_Z of a finite life design; none for the
    /// fatigue limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycles: Option<f64>,
}

impl Endurance {
    pub fn is_default(&self) -> bool {
        *self == Endurance::default()
    }

    /// N_Z if it lies below N_D, where finite life raises the strength.
    pub fn finite_cycles(&self) -> Option<f64> {
        self.cycles.filter(|cycles| *cycles < ENDURANCE_CYCLES)
    }
}
