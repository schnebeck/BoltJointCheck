// BoltJointCheck - crates/bjc-core/src/calc/single/loading.rs
// Additional bolt loads that the working and the alternating stress start from.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, R3, R8 and R9.
//!
//! The working stress hangs on the bolt that the loads pull hardest. The
//! alternating stress (R9/1) hangs on the difference of the bolt loads of
//! both load states, and a bolt that the loads press swings just as far as
//! one that they pull equally hard: its load drops below the preload and
//! returns. So R9 looks for the bolt with the largest range among all bolts
//! of the type, and that can be another one than the bolt of R8.

use super::eccentric::Eccentricity;
use super::reversal::{larger, reverses};

/// Largest relative difference of stresses that count as the same.
const SAME: f64 = 1e-9;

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
    /// Axial load F_A under the upper loads in N of the bolt that swings
    /// furthest; negative where they press it.
    pub axial: f64,
    /// Amount of the additional stress of that bolt under the upper loads
    /// in N/mm^2.
    pub stress: f64,
    /// Index of that bolt; none where all bolts swing alike.
    pub swing_bolt: Option<usize>,
}

/// Load factors of the additional bolt load.
#[derive(Debug, Clone, Copy)]
pub struct Factors<'a> {
    /// Factor of the bolt with the largest axial load.
    pub deciding: f64,
    /// Factor of every bolt whose D_A follows from the geometry; empty
    /// where all bolts share the deciding one.
    pub own: &'a [f64],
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
        factors: Factors,
        axial: &[f64],
        load_ratio: f64,
        section: [f64; 2],
        eccentric: Option<&Eccentricity>,
    ) -> Loading {
        let factor = factors.deciding;
        let added = |load: f64| eccentric.map_or(factor * load, |found| found.added_load(load));
        let moment = |load: f64| eccentric.map_or(0.0, |found| found.bolt_moment(load));
        let most = |value: &dyn Fn(f64) -> f64| {
            let values = axial.iter().map(|load| value(*load));
            values.fold(0.0, f64::max)
        };
        let [additional, highest, bending] = if reverses(load_ratio) {
            let either = most(&|load| larger(added(load), load_ratio));
            [either, most(&added), most(&moment)]
        } else {
            let upper = most(&|load| load);
            [added(upper), added(upper), moment(upper)]
        };
        let amounts: Vec<f64> = axial
            .iter()
            .enumerate()
            .map(|(bolt, load)| match eccentric {
                Some(found) => found.stress(*load),
                None => factors.of(bolt) * load.abs() / section[0],
            })
            .collect();
        let (bolt, stress) = furthest(&amounts, pulled(axial)).unwrap_or((0, 0.0));
        Loading {
            additional,
            amplitude: stress * (1.0 - load_ratio) / 2.0,
            mean: highest * (1.0 + load_ratio) / 2.0,
            bending: bending / section[1],
            axial: axial.get(bolt).copied().unwrap_or(0.0),
            stress,
            swing_bolt: (!alike(&amounts)).then_some(bolt),
        }
    }
}

impl Factors<'_> {
    fn of(&self, bolt: usize) -> f64 {
        self.own.get(bolt).copied().unwrap_or(self.deciding)
    }
}

/// Index of the bolt that the upper loads pull hardest.
fn pulled(axial: &[f64]) -> usize {
    let loads = axial.iter().enumerate();
    let hardest = loads.max_by(|a, b| a.1.total_cmp(b.1));
    hardest.map_or(0, |(bolt, _)| bolt)
}

/// Index and value of the largest entry; `first` where no other entry
/// exceeds it by more than rounding. None without entries.
pub(super) fn furthest(values: &[f64], first: usize) -> Option<(usize, f64)> {
    let mut found = (first, *values.get(first)?);
    for (index, value) in values.iter().enumerate() {
        if *value > found.1 * (1.0 + SAME) {
            found = (index, *value);
        }
    }
    Some(found)
}

/// Whether several bolts swing by the same stress.
fn alike(amounts: &[f64]) -> bool {
    let most = amounts.iter().copied().fold(0.0, f64::max);
    let least = amounts.iter().copied().fold(f64::INFINITY, f64::min);
    amounts.len() > 1 && most - least <= SAME * most
}
