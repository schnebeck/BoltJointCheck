// BoltJointCheck - crates/bjc-core/src/calc/single/fatigue.rs
// Fatigue strength sigma_AS of the bolt thread, (R9/5) and (R9/6).
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.5.3, Eq. (170) to (174).
//!
//! A thread rolled after heat treatment (SG) keeps residual compressive
//! stresses and endures more, the more so the lower its mean load:
//! sigma_ASG = (2 - F_Sm / F_0,2min) sigma_ASV, Eq. (171), with the mean
//! bolt load F_Sm = (F_SAo + F_SAu) / 2 + F_Mzul, Eq. (172), and the yield
//! load F_0,2min = R_p0,2min A_0 of the smallest cross-section. The
//! guideline states the equation for 0.3 <= F_Sm / F_0,2min < 1; below 0.3
//! BoltJointCheck counts with 0.3, which gives the smaller strength. Finite life
//! raises the strength by (N_D / N_Z)^(1/3) for SV, Eq. (173), and by
//! (N_D / N_Z)^(1/6) for SG, Eq. (174), but SG never below SV.
//!
//! Eq. (170) holds for the coarse thread. A fine thread endures less, the
//! more so the stronger the bolt and the finer the thread; the guideline
//! gives one number, up to 30 % less in class 12.9, and BoltJointCheck
//! takes it in full there. For the other classes it names no number, and
//! the input check points at the gap.

use super::equations::{fatigue_limit_rolled_after, fatigue_limit_rolled_before, finite_life};
use crate::assembly::StrengthClass;
use crate::data::thread::Thread;
use crate::endurance::ENDURANCE_CYCLES;
use crate::fastener::Fastener;

/// Lower end of the range of F_Sm / F_0,2min of Eq. (171).
const MEAN_RATIO_MIN: f64 = 0.3;
/// Exponents of finite life, Eq. (173) and (174).
const EXPONENT_BEFORE: f64 = 1.0 / 3.0;
const EXPONENT_AFTER: f64 = 1.0 / 6.0;

/// Share of the fatigue limit that a fine thread keeps in class 12.9.
const FINE_THREAD_SHARE: f64 = 0.7;

/// Share of Eq. (170) that the thread of the bolt keeps.
fn thread_share(fastener: &Fastener) -> f64 {
    if fastener.fine_thread() && fastener.strength == StrengthClass::Class129 {
        FINE_THREAD_SHARE
    } else {
        1.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fatigue {
    /// Fatigue limit sigma_ASV of a thread rolled before heat treatment.
    pub before: f64,
    /// F_Sm / F_0,2min of a thread rolled after heat treatment, Eq. (172).
    pub mean_ratio: Option<f64>,
    /// Fatigue limit sigma_ASG, Eq. (171).
    pub after: Option<f64>,
    /// Number of load cycles N_Z of finite life below N_D.
    pub cycles: Option<f64>,
    /// The strength the check takes: sigma_ASV, sigma_ASG, sigma_AZSV or
    /// sigma_AZSG.
    pub strength: f64,
}

/// The fatigue strength of the bolt thread at the mean additional load
/// `mean` = (F_SAo + F_SAu) / 2 and the permitted assembly preload.
pub fn fatigue(
    fastener: &Fastener,
    thread: &Thread,
    proof_stress: f64,
    [mean, permitted]: [f64; 2],
) -> Fatigue {
    let before = thread_share(fastener) * fatigue_limit_rolled_before(thread.d);
    let endurance = fastener.endurance;
    let yield_load = proof_stress * fastener.smallest_section(thread).area();
    let mean_ratio = endurance
        .rolled_after
        .then(|| (mean + permitted) / yield_load);
    let after =
        mean_ratio.map(|ratio| fatigue_limit_rolled_after(before, ratio.max(MEAN_RATIO_MIN)));
    let cycles = endurance.finite_cycles();
    let strength = match (after, cycles) {
        (None, None) => before,
        (Some(after), None) => after,
        (None, Some(cycles)) => finite_life(before, ENDURANCE_CYCLES / cycles, EXPONENT_BEFORE),
        (Some(after), Some(cycles)) => {
            let ratio = ENDURANCE_CYCLES / cycles;
            finite_life(after, ratio, EXPONENT_AFTER).max(finite_life(
                before,
                ratio,
                EXPONENT_BEFORE,
            ))
        }
    };
    Fatigue {
        before,
        mean_ratio,
        after,
        cycles,
        strength,
    }
}
