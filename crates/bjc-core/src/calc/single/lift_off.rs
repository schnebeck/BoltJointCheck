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
//! (R12/1) with a thermal loss only, or at F_V1min of Eq. (166) beyond the
//! yield point. Every bolting point has its own limit:
//!
//! - concentric bolting point: F_Aab = F_V / (1 - Phi), Eq. (87), where
//!   Phi is the load factor of the relief of the interface; the residual
//!   clamp load F_KR of (R12/1) is then below zero;
//! - eccentric bolting point: F_Aab of Eq. (104) with the working moment
//!   M_B, see `eccentric`. A moment M_B that opens the interface on its
//!   own gives F_Aab below zero.

use super::eccentric::Eccentricity;
use super::loading::{decisive, furthest};
use super::preload::{Demand, Preload};
use super::verify_all;
use crate::model::Joint;

/// The bolting point that is closest to lifting off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lifting {
    /// Index of the bolt among the bolts of its type; none where all bolts
    /// have the same room.
    pub bolt: Option<usize>,
    /// Its axial load F_A; zero where the loads press it.
    pub axial: f64,
    /// Axial load F_Aab at its opening limit; none where the interface does
    /// not lift off under any axial load.
    pub limit: Option<f64>,
}

impl Lifting {
    /// Axial load that is left up to the opening limit.
    fn room(&self) -> f64 {
        self.limit.map_or(f64::INFINITY, |limit| limit - self.axial)
    }
}

/// The opening limit of one bolting point. The relief F_PA grows with F_A,
/// so F_Aab is F_A times the share of the preload in service over F_PA.
fn at_bolt(demand: &Demand, eccentric: Option<&Eccentricity>, ratio: f64) -> Lifting {
    let smallest = demand.preload_service();
    let axial = demand.axial.max(0.0);
    let limit = match eccentric {
        Some(found) => found.opening_limit_at(smallest, ratio),
        None => {
            let pulled = axial > 0.0 && demand.relieved > 0.0;
            pulled.then(|| axial * smallest / demand.relieved)
        }
    };
    Lifting {
        bolt: None,
        axial,
        limit,
    }
}

/// The bolting point with the least room up to its opening limit; none
/// without the loads of the model calculation. `eccentric` holds the
/// eccentric values of every bolt, one entry for all bolts, or none.
pub(super) fn closest(
    preload: &Preload,
    eccentric: &[Eccentricity],
    ratio: f64,
) -> Option<Lifting> {
    let of_bolt = |bolt: usize| eccentric.get(bolt).or(eccentric.first());
    let demands = preload.demands.iter().enumerate();
    let found: Vec<Lifting> = demands
        .map(|(bolt, demand)| at_bolt(demand, of_bolt(bolt), ratio))
        .collect();
    let rooms: Vec<f64> = found.iter().map(|own| -own.room()).collect();
    let (bolt, _) = furthest(&rooms, 0)?;
    Some(Lifting {
        bolt: decisive(&rooms, bolt),
        ..found[bolt]
    })
}

/// The fastener types whose interface lifts off, each with the axial load
/// F_A of the bolt closest to it and the axial load F_Aab at its opening
/// limit. Empty when the model calculation cannot verify the joint.
pub fn lift_off(joint: &Joint) -> Vec<(usize, f64, f64)> {
    let Ok(all) = verify_all(joint) else {
        return Vec::new();
    };
    let lifted = all.iter().filter_map(|verification| {
        let found = verification.lifting?;
        let limit = found.limit?;
        (found.axial > limit).then_some((verification.fastener, found.axial, limit))
    });
    lifted.collect()
}
