// BoltJointCheck - crates/bjc-core/src/calc/single/yielding.rs
// Preload after the first loading of a bolt tightened beyond the yield point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.5.2.3, 5.5.2.4 and example B4.
//!
//! The first loading takes the bolt beyond its yield point once more. The
//! preload F_V1 that remains, Eq. (163), counts with the hardened yield
//! point k_v R_p0,2min, half the thread torque of the tightening, k_tau =
//! 0.5, on the plastic polar section modulus W_Ppl of Eq. (162), the
//! largest additional bolt load F_SAmax, the embedding F_Z and a thermal
//! gain of preload. F_V1 must reach F_Mmin for the joint to work.
//!
//! The smallest preload in service, Eq. (166), is the smaller one of F_V1
//! and F_M0,2min - F_Z, both with the largest friction in the thread
//! mu_Gmax and F_M0,2min of (R7/2) with nu = 1, less a thermal loss. Each
//! bolting point keeps F_KR1min = F_V1min - F_PA of Eq. (164) as its
//! smallest residual clamp load. F_SAmax, F_Z and the thermal change are
//! those of the bolting point itself; the report shows the bolt whose F_V1
//! lies lowest against its F_Mmin.

use super::equations::{preload_after_yield, thread_moment, thread_term};
use super::preload::Preload;
use super::tightening::preload_at;
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::yielding::BeyondYield;

/// Share k_tau of the thread torque that stays in service.
pub const TORSION_SHARE: f64 = 0.5;

/// One coefficient of friction: thread torque M_G and preload F_V1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AfterYield {
    /// Coefficient of friction in the thread mu_G.
    pub friction: f64,
    /// Assembly preload of full utilization of the yield point, F_Mzul or
    /// F_M0,2min.
    pub assembly: f64,
    /// Thread torque M_G in N mm.
    pub moment: f64,
    /// Preload F_V1 after the first loading, Eq. (163).
    pub preload: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Yielding {
    /// Index of the bolt that these values belong to.
    pub bolt: usize,
    pub hardening: f64,
    /// Plastic polar section modulus W_Ppl, Eq. (162).
    pub plastic_modulus: f64,
    /// Largest additional bolt load F_SAmax.
    pub additional: f64,
    /// With mu_Gmin: F_Mzul and F_V1.
    pub smooth: AfterYield,
    /// With mu_Gmax: F_M0,2min and F_V1(mu max).
    pub rough: AfterYield,
    /// Smallest preload in service F_V1min, Eq. (166).
    pub preload_min: f64,
    /// Minimum assembly preload F_Mmin that F_V1 must reach.
    pub required: f64,
}

fn after_yield(
    fastener: &Fastener,
    thread: &Thread,
    proof_stress: f64,
    friction: f64,
    [hardening, additional, embedding, thermal]: [f64; 4],
) -> AfterYield {
    let section = fastener.smallest_section(thread);
    let assembly = preload_at(fastener, thread, proof_stress, [1.0, friction]);
    let term = thread_term(thread.pitch, thread.d2, friction);
    let moment = thread_moment(assembly, thread.d2, term);
    let torsion = moment / section.plastic_polar_modulus();
    let gain = thermal.min(0.0);
    let forces = [additional, embedding, gain];
    let preload = preload_after_yield(
        section.area(),
        hardening * proof_stress,
        torsion,
        TORSION_SHARE,
        forces,
    );
    AfterYield {
        friction,
        assembly,
        moment,
        preload,
    }
}

/// The preloads of the bolt `bolt` after the first loading with its largest
/// additional load `additional`.
fn at_bolt(
    fastener: &Fastener,
    thread: &Thread,
    proof_stress: f64,
    preload: &Preload,
    (bolt, additional): (usize, f64),
) -> Option<Yielding> {
    let BeyondYield {
        friction_thread_max,
        hardening,
    } = fastener.beyond_yield?;
    let (embedding, thermal) = preload.of_bolt(bolt);
    let forces = [
        hardening,
        additional,
        embedding,
        thermal.at(preload.permitted),
    ];
    let at = |friction| after_yield(fastener, thread, proof_stress, friction, forces);
    let smooth = at(fastener.friction_thread);
    let rough = at(friction_thread_max);
    let less_loss = |at: f64| at - thermal.at(at).max(0.0);
    let preload_min = less_loss(rough.preload).min(less_loss(rough.assembly - embedding));
    let own = preload.demands.get(bolt);
    Some(Yielding {
        bolt,
        hardening,
        plastic_modulus: fastener.smallest_section(thread).plastic_polar_modulus(),
        additional,
        smooth,
        rough,
        preload_min,
        required: own.map_or(preload.required_min, |demand| demand.preload_min),
    })
}

/// The preloads after the first loading of every bolt of the type
/// `fastener` with the largest additional loads `additional`; empty for
/// bolts tightened within the elastic range.
pub fn yielding(
    fastener: &Fastener,
    thread: &Thread,
    proof_stress: f64,
    preload: &Preload,
    additional: &[f64],
) -> Vec<Yielding> {
    let bolts = additional.iter().copied().enumerate();
    bolts
        .filter_map(|own| at_bolt(fastener, thread, proof_stress, preload, own))
        .collect()
}

/// The bolt whose F_V1 lies lowest against the F_Mmin it must reach.
pub(super) fn governing(found: &[Yielding]) -> Option<Yielding> {
    let room = |own: &Yielding| own.smooth.preload - own.required;
    let bolts = found.iter().copied();
    bolts.reduce(|worst, next| {
        if room(&next) < room(&worst) {
            next
        } else {
            worst
        }
    })
}

/// Sets the smallest residual clamp load F_KR1min = F_V1min - F_PA of
/// every bolting point, Eq. (164), and its safety against slipping.
pub(super) fn apply(preload: &mut Preload, found: &[Yielding]) {
    for (demand, own) in preload.demands.iter_mut().zip(found) {
        demand.clamp_residual = own.preload_min - demand.relieved;
        let friction = demand.clamp_friction;
        let residual = demand.clamp_residual;
        demand.slip_safety = (friction > 0.0).then(|| residual / friction);
    }
}
