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
use super::bolt_loads::{bolt_loads, BoltLoads};
use super::engagement::Engagement;
use super::equations::{comparative_stress, thread_moment};
use super::fatigue::{self, Fatigue};
use super::head_capacity::{head_capacity, HeadCapacity};
use super::loading::Loading;
use super::preload::Preload;
use super::resilience::clamp_length;
use super::shear::Shear;
use super::tightening::thread_term;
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
    /// The bolts that decide R8, R10 and the checks on F_Smax.
    pub loads: BoltLoads,
    /// Largest additional bolt load F_SAmax, Eq. (84).
    pub additional_load: f64,
    /// Total bolt load F_Smax with a thermal gain of preload, (R8/1).
    pub bolt_load: f64,
    /// Nominal bending stress M_Sbmax / W_b of the additional bending
    /// moment, Eq. (149); zero where the bolt takes no bending.
    pub bending: f64,
    /// Comparative stress sigma_red,B, (R8/4).
    pub working_stress: f64,
    /// Smallest proof stress of the bolt at its operating temperature.
    pub proof_stress: f64,
    /// Safety S_F against exceeding the yield point, (R8/5-2).
    pub yield_safety: f64,
    /// Alternating stress sigma_a, (R9/1).
    pub amplitude: f64,
    /// Axial load, additional stresses under the upper and the lower loads
    /// and index of the bolt that swings furthest, see `Loading`.
    pub swing_axial: f64,
    pub swing_stress: f64,
    pub swing_lower: f64,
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
    /// R11 with a standard nut: its class carries the bolt, and the bolt
    /// reaches through it. None without nut.
    pub nut_carries: Option<bool>,
    /// R11 of a tapped thread joint: length of engagement. None with a nut.
    pub engagement: Option<Engagement>,
    /// Least shear strength that the hot body with the internal thread needs
    /// while its strengths at the operating temperature are not known.
    pub engagement_unproven: Option<f64>,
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

impl Checks {
    /// Least p_G that the hot bodies and washers need whose value at the
    /// operating temperature is not known.
    pub fn pressure_unproven(&self) -> Option<f64> {
        let open = self.bearings.iter().filter_map(Bearing::unproven);
        open.max_by(f64::total_cmp)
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
    loading: &Loading,
) -> Result<Checks, CalcError> {
    let assembly = &joint.assembly;
    // (R8/2) and (R8/3) on the smallest cross-section A_0 with d_0; Eq.
    // (149) adds the bending of the additional moment.
    let smallest = fastener.smallest_section(thread);
    let loads = bolt_loads(preload, loading, smallest);
    let moment = thread_moment(preload.permitted, thread.d2, thread_term(fastener, thread));
    let torsion = moment / smallest.polar_modulus();
    let working_stress = comparative_stress(loads.tension, torsion, TORSION_SHARE);

    let working_proof = fastener.working_proof_stress();

    let amplitude = loading.amplitude;
    let fatigue = fastener.strength.high_strength().then(|| {
        let loads = [loading.mean, preload.permitted];
        fatigue::fatigue(fastener, thread, proof_stress, loads)
    });
    let fatigue_limit = fatigue.map(|found| found.strength);
    let fatigue_safety = fatigue_limit
        .filter(|_| amplitude > 0.0)
        .map(|limit| limit / amplitude);

    // Beyond the yield point (R10/3) takes 1.4 F_MTab for the spread of the
    // yield point in assembly and service alike.
    let [assembled, pressing] = match fastener.beyond_yield {
        Some(_) => [YIELD_SPREAD * preload.tabulated; 2],
        None => [preload.permitted, loads.pressing],
    };
    let bearings = bearing::bearings(joint, fastener, assembled, pressing)?;
    let worst = *bearing::governing(&bearings);
    let reaches =
        fastener.length_below_bearing() >= clamp_length(joint, fastener) + fastener.nut_height();
    let nut_carries = assembly
        .has_nut()
        .then(|| fastener.nut.carries(fastener.strength) && reaches);

    Ok(Checks {
        loads,
        additional_load: loads.additional,
        bolt_load: loads.load,
        bending: loads.bending,
        working_stress,
        proof_stress: working_proof,
        yield_safety: working_proof / working_stress,
        amplitude,
        swing_axial: loading.axial,
        swing_stress: loading.stress,
        swing_lower: loading.stress_lower,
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
        engagement_unproven: None,
        slip: smallest_slip_safety(preload),
        slip_required: joint.assembly.slip_required,
        head_capacity: head_capacity(fastener, thread, loads.load),
        shear: None,
        yielding: None,
    })
}
