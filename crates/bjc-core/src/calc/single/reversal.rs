// BoltJointCheck - crates/bjc-core/src/calc/single/reversal.rs
// Working loads that reverse their direction: the worse one of both load states.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The lower working loads are the upper ones times the load ratio. A
//! ratio below zero turns the loads around: a bolt that the upper loads
//! press together is pulled by the lower ones. Every step of VDI 2230
//! Blatt 1 asks for the largest load of a bolting point, so with such a
//! ratio each value counts in the state where it is larger.
//!
//! The ratio is -1 at least, so the upper loads are never smaller than the
//! lower ones. The transverse load therefore counts with its upper value,
//! also beside an axial load of the lower state. That is exact at -1 and on
//! the safe side in between.
//!
//! The bending moment of a bolt turns with the loads. The stress of one
//! fibre then runs from +M / W to -M / W, so the amounts of both moments
//! add up in the range of the alternating stress.

/// Whether the working loads reverse their direction.
pub fn reverses(ratio: f64) -> bool {
    ratio < 0.0
}

/// The larger one of the values under the upper and the lower loads where
/// the loads reverse; the upper value where they keep their direction.
pub fn larger([upper, lower]: [f64; 2], ratio: f64) -> f64 {
    if reverses(ratio) {
        upper.max(lower)
    } else {
        upper
    }
}

/// Additional load of one bolt: the force F_SA in N and the amount of the
/// bending moment M_SA in N mm.
pub type Added = [f64; 2];

/// The states of the governing bolt of a model under loads that reverse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reversed {
    /// The bolt with the largest nominal stress in one of the states.
    pub bolt: usize,
    /// Its load in that state and in the other one.
    pub upper: Added,
    pub other: Added,
}

/// Nominal stress of a load on the stress area and the section modulus,
/// VDI 2230 Blatt 2:2014-12, Eq. (93).
pub fn nominal([force, moment]: Added, [area, modulus]: [f64; 2]) -> f64 {
    force / area + moment.abs() / modulus
}

/// Half the range of the stress between two load states, in the fibre
/// where it is largest: the change of the bending counts there with the
/// sign of the change of the force. The amounts of both moments add up
/// where the loads reverse and with them the moments. Loads that reverse
/// pass through zero, where the bolt carries the preload alone; a bolt that
/// both states pull swings from there.
pub fn half_range([first, second]: [Added; 2], [area, modulus]: [f64; 2], ratio: f64) -> f64 {
    let apart = (first[0] - second[0]).abs();
    let [one, other] = [first[1].abs(), second[1].abs()];
    let [force, moment] = if reverses(ratio) {
        [apart.max(first[0].abs()).max(second[0].abs()), one + other]
    } else {
        [apart, (one - other).abs()]
    };
    (force / area + moment / modulus) / 2.0
}

/// The governing bolt of a model with the loads `states` of every bolt
/// under the upper and the lower working loads; none without a bolt.
pub fn governing(states: &[[Added; 2]], section: [f64; 2]) -> Option<Reversed> {
    let ordered = |(bolt, [first, second]): (usize, &[Added; 2])| {
        let [upper, other] = if nominal(*second, section) > nominal(*first, section) {
            [*second, *first]
        } else {
            [*first, *second]
        };
        Reversed { bolt, upper, other }
    };
    let bolts = states.iter().enumerate().map(ordered);
    bolts.reduce(|best, next| {
        if nominal(next.upper, section) > nominal(best.upper, section) {
            next
        } else {
            best
        }
    })
}
