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
//! Every bolt has its own additional load F_SA and M_SA in both load
//! states. The static checks look for the bolt and the state that decide
//! each of them (see `bolt_loads`). The alternating stress (R9/1) hangs on
//! the difference of the bolt loads of both states, and a bolt that the
//! loads press swings just as far as one that they pull equally hard: its
//! load drops below the preload and returns. So R9 looks for the bolt with
//! the largest range among all bolts of the type, and that can be another
//! one than the bolt of R8.
//!
//! Loads that reverse pass through zero. Where the joint tilts about its
//! edges both states can pull the same bolt; it then swings between zero
//! and the larger one of its loads.

use super::eccentric::Eccentricity;
use super::reversal::{reverses, Added};

/// Largest relative difference of stresses that count as the same.
const SAME: f64 = 1e-9;

/// Additional loads of the bolts that the checks start from.
#[derive(Debug, Clone, PartialEq)]
pub struct Loading {
    /// F_SA and M_SA of every bolt in the states of the static checks: the
    /// upper loads, and the lower ones where the loads reverse or the
    /// preload alone where they do not.
    pub states: Vec<[Added; 2]>,
    /// Alternating stress sigma_a in N/mm^2; zero where none is evaluated.
    pub amplitude: f64,
    /// Mean additional bolt load (F_SAo + F_SAu) / 2 in N, Eq. (172).
    pub mean: f64,
    /// Axial load F_A under the upper loads in N of the bolt that swings
    /// furthest; negative where they press it.
    pub axial: f64,
    /// Amount of the additional stress of that bolt under the upper loads
    /// in N/mm^2, and its stress under the lower ones, negative where the
    /// loads reverse.
    pub stress: f64,
    pub stress_lower: f64,
    /// Index of that bolt; none where all bolts swing alike.
    pub swing_bolt: Option<usize>,
}

/// How a bolting point passes the axial load on to its bolt.
#[derive(Debug, Clone, Copy)]
pub struct Bearer<'a> {
    /// Load factor Phi of the additional bolt load.
    pub factor: f64,
    pub eccentric: Option<&'a Eccentricity>,
}

impl Bearer<'_> {
    /// F_SA and M_SA at the axial load `axial` with the share `share` of
    /// the working moment M_B: Phi F_A, Eq. (84), or Eq. (96) and (184).
    fn added(&self, axial: f64, share: f64) -> Added {
        match self.eccentric {
            Some(found) => [
                found.added_load(axial, share),
                found.bolt_moment(axial, share),
            ],
            None => [self.factor * axial, 0.0],
        }
    }

    /// Amount of the additional stress for R9: Phi F_A / A_S of (R9/1) or
    /// sigma_SAb of Eq. (186).
    fn stress(&self, axial: f64, share: f64, area: f64) -> f64 {
        match self.eccentric {
            Some(found) => found.stress_at(axial, share),
            None => (self.factor * axial).abs() / area,
        }
    }
}

impl Loading {
    /// Loads of the model calculation. `axial` holds the axial loads of
    /// every bolt under the upper and the lower loads, `bearer` gives the
    /// bolting point of a bolt, `area` is the stress area A_S. A working
    /// moment M_B follows the loads with the load ratio.
    pub fn of_axial<'a>(
        bearer: impl Fn(usize) -> Bearer<'a>,
        axial: &[[f64; 2]],
        load_ratio: f64,
        area: f64,
    ) -> Loading {
        let turns = reverses(load_ratio);
        let bolts = || axial.iter().enumerate();
        let both = |(bolt, [upper, lower]): (usize, &[f64; 2])| {
            let own = bearer(bolt);
            [own.added(*upper, 1.0), own.added(*lower, load_ratio)]
        };
        let range = |(bolt, [upper, lower]): (usize, &[f64; 2])| {
            let own = bearer(bolt);
            let apart = own.stress(upper - lower, 1.0 - load_ratio, area);
            if !turns {
                return apart;
            }
            let one = own.stress(*upper, 1.0, area);
            let other = own.stress(*lower, load_ratio, area);
            apart.max(one).max(other)
        };
        let mean = |[upper, lower]: [Added; 2]| (upper[0] + lower[0]) / 2.0;
        let states: Vec<[Added; 2]> = bolts().map(both).collect();
        let ranges: Vec<f64> = bolts().map(range).collect();
        let (bolt, widest) = furthest(&ranges, pulled(axial)).unwrap_or((0, 0.0));
        let [upper, lower] = axial.get(bolt).copied().unwrap_or_default();
        let stress = |load: f64, share: f64| bearer(bolt).stress(load, share, area);
        let below = stress(lower, load_ratio);
        Loading {
            amplitude: widest / 2.0,
            mean: states.iter().copied().map(mean).fold(0.0, f64::max),
            states: states
                .into_iter()
                .map(|[upper, lower]| [upper, if turns { lower } else { [0.0; 2] }])
                .collect(),
            axial: upper,
            stress: stress(upper, 1.0),
            stress_lower: if turns { -below } else { below },
            swing_bolt: decisive(&ranges, bolt),
        }
    }
}

impl Loading {
    /// F_SAmax of every bolt over its states; zero at least.
    pub fn largest_forces(&self) -> Vec<f64> {
        let largest = |[one, other]: &[Added; 2]| one[0].max(other[0]).max(0.0);
        self.states.iter().map(largest).collect()
    }
}

/// Index of the bolt that the upper loads pull hardest.
fn pulled(axial: &[[f64; 2]]) -> usize {
    let loads = axial.iter().enumerate();
    let hardest = loads.max_by(|a, b| a.1[0].total_cmp(&b.1[0]));
    hardest.map_or(0, |(bolt, _)| bolt)
}

/// Index and value of the largest entry; `first` where no other entry
/// exceeds it by more than rounding. None without entries.
pub(super) fn furthest(values: &[f64], first: usize) -> Option<(usize, f64)> {
    let mut found = (first, *values.get(first)?);
    for (index, value) in values.iter().enumerate() {
        if *value > found.1 + SAME * found.1.abs() {
            found = (index, *value);
        }
    }
    Some(found)
}

/// The bolt `bolt` as the one that decides; none where several bolts have
/// the same value.
pub(super) fn decisive(values: &[f64], bolt: usize) -> Option<usize> {
    let most = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let least = values.iter().copied().fold(f64::INFINITY, f64::min);
    let alike = values.len() > 1 && most - least <= SAME * most.abs();
    (!alike).then_some(bolt)
}
