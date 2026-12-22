// BoltJointCheck - crates/bjc-core/src/calc/single/bolt_loads.rs
// Largest load, tension and bearing force among the bolts of a type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, (R8/1), (R8/2) with Eq. (149) and
//! (R10/2).
//!
//! Three values bound the bolts of a type: the largest tension in the
//! cross-section A_0, which holds the bending; the largest bolt load
//! F_Smax, on which head, shearing and the first loading beyond the yield
//! point depend; and the largest force on the bearing surfaces. Each can
//! belong to another bolt, since the bolts differ in F_SA, M_SA, the loss
//! F_Z and the thermal change of the preload.

use super::loading::{decisive, furthest, Loading};
use super::preload::Preload;
use crate::shank::CrossSection;

/// The values that decide R8, R10 and the checks on F_Smax.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltLoads {
    /// Largest additional bolt load F_SAmax in N; zero at least.
    pub additional: f64,
    /// Largest bolt load F_Smax in N, (R8/1).
    pub load: f64,
    /// Bolt of `load`; none where all bolts carry the same.
    pub load_bolt: Option<usize>,
    /// Largest tension in N/mm^2, (R8/2) with Eq. (149), and the bending
    /// stress in it.
    pub tension: f64,
    pub bending: f64,
    pub tension_bolt: Option<usize>,
    /// Largest force on the bearing surfaces in N, (R10/2).
    pub pressing: f64,
    pub pressing_bolt: Option<usize>,
}

/// The largest value of a bolt over its states.
fn over_states(states: &[[f64; 2]; 2], value: impl Fn(&[f64; 2]) -> f64) -> f64 {
    states.iter().map(value).fold(f64::NEG_INFINITY, f64::max)
}

/// The decisive values of the bolts with the loads `loading` at the largest
/// preload; `section` is the cross-section A_0.
pub fn bolt_loads(preload: &Preload, loading: &Loading, section: CrossSection) -> BoltLoads {
    let permitted = preload.permitted;
    let [area, modulus] = [section.area(), section.bending_modulus()];
    // A thermal gain of preload, Delta F_Vth < 0 of Eq. (117), raises the
    // bolt load; a loss counts as none, (R8/1) and (R10/2).
    let gain = |bolt: usize, at: f64| -preload.of_bolt(bolt).1.at(at).min(0.0);
    let largest = |value: &dyn Fn(usize, &[[f64; 2]; 2]) -> f64| {
        let bolts = loading.states.iter().enumerate();
        let values: Vec<f64> = bolts.map(|(bolt, states)| value(bolt, states)).collect();
        let (bolt, most) = furthest(&values, 0).unwrap_or((0, permitted));
        (bolt, most, decisive(&values, bolt))
    };
    let force = |states: &[[f64; 2]; 2]| over_states(states, |state| state[0]).max(0.0);
    let (_, additional, _) = largest(&|_, states| force(states));
    let full = |bolt: usize| permitted + gain(bolt, permitted);
    let (_, load, load_bolt) = largest(&|bolt, states| full(bolt) + force(states));
    let stress = |state: &[f64; 2]| state[0] / area + state[1] / modulus;
    let (bent, tension, tension_bolt) =
        largest(&|bolt, states| full(bolt) / area + over_states(states, stress).max(0.0));
    let bending = loading.states.get(bent).map_or(0.0, |[one, other]| {
        let state = if stress(other) > stress(one) {
            other
        } else {
            one
        };
        state[1] / modulus
    });
    // The largest preload in service is F_Vmax = F_Mzul - F_Z, as F_Mmin =
    // F_Vmin + F_Z of Eq. (135).
    let (_, pressing, pressing_bolt) = largest(&|bolt, states| {
        let served = permitted - preload.of_bolt(bolt).0;
        served + gain(bolt, served) + force(states)
    });
    BoltLoads {
        additional,
        load,
        load_bolt,
        tension,
        bending,
        tension_bolt,
        pressing,
        pressing_bolt,
    }
}
