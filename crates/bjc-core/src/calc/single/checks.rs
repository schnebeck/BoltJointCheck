// BoltJointCheck - crates/bjc-core/src/calc/single/checks.rs
// Working stress, alternating stress, surface pressure and slipping.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, calculation steps R8 to R12.
//!
//! The additional bolt load is F_SA = Phi F_A, Eq. (84). For the bolt loads
//! of a rigid body model Phi is Phi_K, that is the load introduction factor
//! n = 1 (VDI 2230 Blatt 2:2014-12, note a) of Figure 2); with a given
//! factor n it is Phi_n = n Phi_K.

use super::bearing::{self, Bearing};
use super::eccentric::Eccentricity;
use super::engagement::Engagement;
use super::equations::{comparative_stress, thread_moment};
use super::fatigue::{self, Fatigue};
use super::head_capacity::{head_capacity, HeadCapacity};
use super::preload::{thread_term, Preload};
use super::reversal::{larger, reverses};
use super::shear::Shear;
use super::yielding::Yielding;
use crate::calc::CalcError;
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::model::Joint;

/// Share k_tau of the torsional stress that remains in service, (R8/4).
const TORSION_SHARE: f64 = 0.5;
/// Factor on F_MTab for the spread of the yield point, (R10/3).
const YIELD_SPREAD: f64 = 1.4;

#[derive(Debug, Clone, PartialEq)]
pub struct Checks {
    /// Largest additional bolt load F_SAmax, Eq. (84).
    pub additional_load: f64,
    /// Total bolt load F_Smax with a thermal gain of preload, (R8/1).
    pub bolt_load: f64,
    /// Nominal bending stress M_Sbmax / W_b of the additional bending
    /// moment, Eq. (149); zero where the bolt takes no bending.
    pub bending: f64,
    /// Comparative stress sigma_red,B, (R8/4).
    pub working_stress: f64,
    /// Safety S_F against exceeding the yield point, (R8/5-2).
    pub yield_safety: f64,
    /// Alternating stress sigma_a, (R9/1).
    pub amplitude: f64,
    /// Axial load, additional stress and index of the bolt that decides the
    /// alternating stress, see `Loading`.
    pub swing_axial: f64,
    pub swing_stress: f64,
    pub swing_bolt: Option<usize>,
    /// Fatigue strength sigma_AS of the thread, (R9/5) or of finite life,
    /// (R9/6); none for stainless steel bolts, for which VDI 2230 Blatt 1,
    /// 5.5.3, refers to the literature and gives no value.
    pub fatigue_limit: Option<f64>,
    /// Safety S_D, (R9/4); none without alternating stress or fatigue limit.
    pub fatigue_safety: Option<f64>,
    /// How the fatigue strength follows; none without a fatigue limit.
    pub fatigue: Option<Fatigue>,
    /// Surface pressures of all bearing surfaces, R10.
    pub bearings: Vec<Bearing>,
    /// Surface pressures and safety S_p of the bearing surface that governs.
    pub pressure_assembly: f64,
    pub pressure_working: f64,
    pub pressure_safety: f64,
    /// R11 with a standard nut: its class carries the bolt. None without nut.
    pub nut_carries: Option<bool>,
    /// R11 of a tapped thread joint: length of engagement. None with a nut.
    pub engagement: Option<Engagement>,
    /// Smallest safety S_G against slipping and the index of its bolt, (R12/4).
    pub slip: Option<(usize, f64)>,
    /// Safety S_G,erf against slipping that the user requires.
    pub slip_required: f64,
    /// Load capacity of a countersunk head; none for other heads.
    pub head_capacity: Option<HeadCapacity>,
    /// Shearing and hole bearing after slipping, R12; none without
    /// transverse load.
    pub shear: Option<Shear>,
    /// Preloads after the first loading of a bolt tightened beyond the
    /// yield point.
    pub yielding: Option<Yielding>,
}

/// Additional load of the bolt that the checks start from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loading {
    /// Largest additional bolt load F_SAmax in N.
    pub additional: f64,
    /// Alternating stress sigma_a in N/mm^2; zero where none is evaluated.
    pub amplitude: f64,
    /// Mean additional bolt load (F_SAo + F_SAu) / 2 in N, Eq. (172).
    pub mean: f64,
    /// Nominal bending stress M_Sbmax / W_S of the additional bending
    /// moment in N/mm^2, Eq. (149); zero where the bolt takes no bending.
    pub bending: f64,
    /// Axial load F_A under the upper loads in N of the bolt that decides
    /// the alternating stress.
    pub axial: f64,
    /// Additional stress of that bolt under the upper loads in N/mm^2,
    /// counted as an amount where the loads reverse.
    pub stress: f64,
    /// Index of that bolt where the loads reverse; otherwise it is the
    /// bolt with the largest axial load.
    pub swing_bolt: Option<usize>,
}

impl Loading {
    /// Loads of the model calculation: F_SAmax = Phi F_Amax, Eq. (84) and
    /// (94), with Phi*_m / s_sym M_B of an eccentric bolting point, Eq.
    /// (96). The additional stress is Phi F_A / A_S for the alternating
    /// stress of (R9/1), sigma_SAb of Eq. (186) for the one of (R9/2); the
    /// lower loads are `load_ratio` times the upper ones. `axial` holds the
    /// axial load of every bolt under the upper loads, `section` the stress
    /// area A_S and the section modulus W_b of the cross-section A_0
    /// against bending, Eq. (149).
    pub fn of_axial(
        factor: f64,
        axial: &[f64],
        load_ratio: f64,
        section: [f64; 2],
        eccentric: Option<&Eccentricity>,
    ) -> Loading {
        if reverses(load_ratio) {
            return Loading::of_reversed(factor, axial, load_ratio, section, eccentric);
        }
        let upper = axial.iter().copied().fold(0.0, f64::max);
        let additional = factor * upper + eccentric.map_or(0.0, |found| found.moment_load);
        let stress = match eccentric {
            Some(found) => found.stress(upper),
            None => factor * upper / section[0],
        };
        Loading {
            additional,
            amplitude: stress * (1.0 - load_ratio) / 2.0,
            mean: additional * (1.0 + load_ratio) / 2.0,
            bending: eccentric.map_or(0.0, |found| found.bolt_moment(upper) / section[1]),
            axial: upper,
            stress,
            swing_bolt: None,
        }
    }

    /// The same for loads that reverse. Every bolt swings between its
    /// additional stress and that stress times the ratio, so the bolt with
    /// the largest amount has the largest alternating stress, whether the
    /// upper loads pull or press it.
    fn of_reversed(
        factor: f64,
        axial: &[f64],
        load_ratio: f64,
        section: [f64; 2],
        eccentric: Option<&Eccentricity>,
    ) -> Loading {
        let added = |load: f64| eccentric.map_or(factor * load, |found| found.added_load(load));
        let amount = |load: f64| match eccentric {
            Some(found) => found.stress_amount(load),
            None => added(load).abs() / section[0],
        };
        let bending = |load: f64| eccentric.map_or(0.0, |found| found.bolt_moment(load));
        let most = |value: &dyn Fn(f64) -> f64| {
            let values = axial.iter().map(|load| value(*load));
            values.fold(0.0, f64::max)
        };
        let amounts = axial.iter().map(|load| amount(*load)).enumerate();
        let swing = amounts.max_by(|a, b| a.1.total_cmp(&b.1));
        let (bolt, stress) = swing.unwrap_or((0, 0.0));
        Loading {
            additional: most(&|load| larger(added(load), load_ratio)),
            amplitude: stress * (1.0 - load_ratio) / 2.0,
            mean: most(&added) * (1.0 + load_ratio) / 2.0,
            bending: most(&bending) / section[1],
            axial: axial.get(bolt).copied().unwrap_or(0.0),
            stress,
            swing_bolt: Some(bolt),
        }
    }
}

fn smallest_slip_safety(preload: &Preload) -> Option<(usize, f64)> {
    preload
        .demands
        .iter()
        .enumerate()
        .filter_map(|(index, demand)| demand.slip_safety.map(|safety| (index, safety)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

pub fn checks(
    joint: &Joint,
    fastener: &Fastener,
    thread: &Thread,
    proof_stress: f64,
    preload: &Preload,
    loading: Loading,
) -> Result<Checks, CalcError> {
    let assembly = &joint.assembly;
    let additional_load = loading.additional;
    // A thermal gain of preload, Delta F_Vth < 0 of Eq. (117) at F_Mzul,
    // raises the bolt load; a loss counts as none, (R8/1) and (R10/2).
    let gain = |at: f64| preload.thermal.at(at).min(0.0);
    let bolt_load = preload.permitted + additional_load - gain(preload.permitted);

    // (R8/2) and (R8/3) on the smallest cross-section A_0 with d_0; Eq.
    // (149) adds the bending of the largest additional moment.
    let smallest = fastener.smallest_section(thread);
    let tension = bolt_load / smallest.area() + loading.bending;
    let moment = thread_moment(preload.permitted, thread.d2, thread_term(fastener, thread));
    let torsion = moment / smallest.polar_modulus();
    let working_stress = comparative_stress(tension, torsion, TORSION_SHARE);

    let amplitude = loading.amplitude;
    let steel = fastener.strength.stainless().is_none();
    let fatigue = steel.then(|| {
        let loads = [loading.mean, preload.permitted];
        fatigue::fatigue(fastener, thread, proof_stress, loads)
    });
    let fatigue_limit = fatigue.map(|found| found.strength);
    let fatigue_safety = fatigue_limit
        .filter(|_| amplitude > 0.0)
        .map(|limit| limit / amplitude);

    // (R10/2): the largest preload in service F_Vmax = F_Mzul - F_Z, as
    // F_Mmin = F_Vmin + F_Z of Eq. (135), plus F_SAmax; a thermal loss
    // counts as none. Beyond the yield point (R10/3) takes 1.4 F_MTab for
    // the spread of the yield point in assembly and service alike.
    let largest = preload.permitted - preload.embedding_loss;
    let pressing = largest + additional_load - gain(largest);
    let [assembled, pressing] = match fastener.beyond_yield {
        Some(_) => [YIELD_SPREAD * preload.tabulated; 2],
        None => [preload.permitted, pressing],
    };
    let bearings = bearing::bearings(joint, fastener, assembled, pressing)?;
    let worst = *bearing::governing(&bearings);
    let nut_carries = assembly
        .has_nut()
        .then(|| fastener.nut.carries(fastener.strength));

    Ok(Checks {
        additional_load,
        bolt_load,
        bending: loading.bending,
        working_stress,
        yield_safety: proof_stress / working_stress,
        amplitude,
        swing_axial: loading.axial,
        swing_stress: loading.stress,
        swing_bolt: loading.swing_bolt,
        fatigue_limit,
        fatigue_safety,
        fatigue,
        bearings,
        pressure_assembly: worst.pressure_assembly,
        pressure_working: worst.pressure_working,
        pressure_safety: worst.safety,
        nut_carries,
        engagement: None,
        slip: smallest_slip_safety(preload),
        slip_required: joint.assembly.slip_required,
        head_capacity: head_capacity(fastener, thread, bolt_load),
        shear: None,
        yielding: None,
    })
}
