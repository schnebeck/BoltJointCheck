// BoltJointCheck - crates/bjc-core/src/calc/single/lift_off.rs
// Whether the interface at a bolt lifts off under the loads of the model calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.3.1.1 with Eq. (87), 5.3.2 with
//! Eq. (104) and 5.3.3.
//!
//! The relations of Blatt 1 hold up to the opening limit, the axial load
//! F_Aab at which the interface starts to lift off. Beyond it the
//! additional bolt load grows progressively and cannot be determined
//! exactly (5.3.3). The opening limit is taken at the smallest preload in
//! service F_V = F_Mzul / alpha_A - F_Z - Delta F_Vth, the preload of
//! (R12/1) with a thermal loss only:
//!
//! - concentric bolting point: F_Aab = F_V / (1 - Phi), Eq. (87), where
//!   Phi is the load factor of the relief of the interface; the residual
//!   clamp load F_KR of (R12/1) is then below zero;
//! - eccentric bolting point: F_Aab of Eq. (104) with the working moment
//!   M_B, see `eccentric`. A moment M_B that opens the interface on its
//!   own gives F_Aab below zero.

use super::{verify_all, yielding, Verification};
use crate::model::Joint;

/// Largest axial load F_Amax of the bolts of a verification.
fn largest_axial(found: &Verification) -> f64 {
    let loads = found.preload.demands.iter().map(|demand| demand.axial);
    loads.fold(0.0, f64::max)
}

/// Axial load F_Aab at the opening limit of a verification; none where
/// the interface does not lift off under any axial load.
fn opening_limit(joint: &Joint, found: &Verification) -> Option<f64> {
    if let Some(eccentric) = &found.eccentric {
        return eccentric.opening_limit;
    }
    let fastener = &joint.fasteners[found.fastener];
    let preload = &found.preload;
    let smallest = yielding::smallest_in_service(fastener, preload);
    let relief = 1.0 - found.resilience.factor_clamp;
    (relief > 0.0).then(|| smallest / relief)
}

/// The fastener types whose interface lifts off, each with its largest
/// axial load F_Amax and the axial load F_Aab at the opening limit. Empty
/// when the model calculation cannot verify the joint.
pub fn lift_off(joint: &Joint) -> Vec<(usize, f64, f64)> {
    let Ok(all) = verify_all(joint) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for verification in &all {
        let axial = largest_axial(verification);
        let Some(limit) = opening_limit(joint, verification) else {
            continue;
        };
        if axial > limit {
            found.push((verification.fastener, axial, limit));
        }
    }
    found
}
