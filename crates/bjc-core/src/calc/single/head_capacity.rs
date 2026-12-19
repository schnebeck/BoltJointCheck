// BoltJointCheck - crates/bjc-core/src/calc/single/head_capacity.rs
// Load capacity of a countersunk head against the largest bolt load.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: DIN EN ISO 10642:2026-06, note 2 to clause 1 and Table 5. The
//! head of a countersunk screw carries 80 % of the load of its thread; the
//! whole screw has to reach the minimum ultimate tensile loads of Table 5.
//! The minimum ultimate tensile load of a screw with full loadability is
//! A_s R_m,min after DIN EN ISO 898-1:2013-05. VDI 2230 has no check of the
//! head; taking Table 5 as the limit of the head under the largest bolt
//! load F_Smax is an assumption outside VDI 2230. For a size or a thread
//! that Table 5 does not hold, and for stainless steel classes, the limit
//! is 80 % of A_s R_m,min.

use crate::data::countersunk::breaking_force;
use crate::data::strength::tensile_strength;
use crate::data::thread::{self, Thread};
use crate::fastener::Fastener;

/// Share of the load capacity of the thread that the head carries.
pub const REDUCTION: f64 = 0.8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadCapacity {
    /// Minimum ultimate tensile load A_s R_m,min of a screw with full
    /// loadability in N.
    pub full: f64,
    /// Minimum ultimate tensile load of the countersunk screw in N.
    pub reduced: f64,
    /// Whether `reduced` is the value of Table 5.
    pub tabled: bool,
    /// Largest bolt load F_Smax in N.
    pub bolt_load: f64,
    /// Safety S_K = reduced / F_Smax.
    pub safety: f64,
}

/// Capacity of the head of a countersunk screw under the bolt load
/// `bolt_load`; none for other heads.
pub fn head_capacity(fastener: &Fastener, thread: &Thread, bolt_load: f64) -> Option<HeadCapacity> {
    fastener.cone()?;
    let full = thread.stress_area() * tensile_strength(fastener.strength, thread.d);
    let coarse = thread::coarse(thread.d).is_some_and(|coarse| coarse.pitch == thread.pitch);
    let tabled = breaking_force(fastener.strength, thread.d).filter(|_| coarse);
    let reduced = tabled.unwrap_or(REDUCTION * full);
    Some(HeadCapacity {
        full,
        reduced,
        tabled: tabled.is_some(),
        bolt_load,
        safety: reduced / bolt_load,
    })
}
