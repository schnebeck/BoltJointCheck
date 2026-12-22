// BoltJointCheck - crates/bjc-core/src/yielding.rs
// Tightening beyond the yield point: the inputs of a yield- or angle-controlled bolt.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.5.2.3, 5.5.2.4, (R7/2), (R10/3) and
//! example B4.
//!
//! A yield- or angle-controlled tightening takes the bolt to its yield
//! point. The permitted assembly preload is then F_Mzul = F_MTab / nu, the
//! preload of full utilization of the yield point. The first loading
//! hardens the bolt and takes most of the torsion out of it; the preload
//! F_V1 that remains follows from Eq. (163) with the hardening coefficient
//! k_v. The smallest preload F_V1min of Eq. (166) and the smallest clamp
//! load F_KR1min of Eq. (164) take the largest friction in the thread
//! mu_Gmax.

use serde::{Deserialize, Serialize};

/// Hardening coefficient k_v, the middle of the range 1.1 to 1.2 of
/// 5.5.2.3 and the value of example B4.
pub const HARDENING: f64 = 1.15;
/// Spread of mu_G from the smallest to the largest coefficient of example
/// B4: 0.08 to 0.14, within friction class B of Table A5.
pub const FRICTION_SPREAD: f64 = 0.06;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BeyondYield {
    /// Largest coefficient of friction in the thread, mu_Gmax.
    pub friction_thread_max: f64,
    /// Hardening coefficient k_v of the bolt material.
    pub hardening: f64,
}

impl BeyondYield {
    /// The values for a bolt whose smallest coefficient of friction in the
    /// thread is `friction_thread`.
    pub fn for_friction(friction_thread: f64) -> BeyondYield {
        BeyondYield {
            friction_thread_max: friction_thread + FRICTION_SPREAD,
            hardening: HARDENING,
        }
    }
}
