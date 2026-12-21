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

/// The larger one of the values under the upper and the lower loads;
/// `value` grows in proportion to the loads. The upper value where the
/// loads keep their direction.
pub fn larger(value: f64, ratio: f64) -> f64 {
    if reverses(ratio) {
        value.max(ratio * value)
    } else {
        value
    }
}

/// Additional load of one bolt from a model: the force in N and the
/// amount of the bending moment in N mm.
type Added = [f64; 2];

/// The states of the bolts under loads that reverse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reversed {
    /// The bolt with the largest nominal stress in one of the states.
    pub bolt: usize,
    /// Its load in that state and in the other one.
    pub upper: Added,
    pub other: Added,
    /// The bolt with the largest alternating stress and that stress in
    /// N/mm^2.
    pub swing: (usize, f64),
}

/// Nominal stress of a load on the stress area and the section modulus,
/// VDI 2230 Blatt 2:2014-12, Eq. (93).
pub fn nominal([force, moment]: Added, [area, modulus]: [f64; 2]) -> f64 {
    force / area + moment.abs() / modulus
}

/// Half the range of the stress between two states whose moments point in
/// opposite directions.
fn half_range(first: Added, second: Added, [area, modulus]: [f64; 2]) -> f64 {
    let force = (first[0] - second[0]).abs();
    let moment = first[1].abs() + second[1].abs();
    (force / area + moment / modulus) / 2.0
}

/// The governing bolts of a model with the loads `states` of every bolt
/// under the upper and the lower working loads; none without a bolt.
pub fn governing(states: &[[Added; 2]], section: [f64; 2]) -> Option<Reversed> {
    let ordered = |[first, second]: [Added; 2]| {
        if nominal(second, section) > nominal(first, section) {
            [second, first]
        } else {
            [first, second]
        }
    };
    let mut found: Option<Reversed> = None;
    for (bolt, state) in states.iter().enumerate() {
        let [upper, other] = ordered(*state);
        let swing = (bolt, half_range(upper, other, section));
        let own = Reversed {
            bolt,
            upper,
            other,
            swing,
        };
        let Some(best) = found.as_mut() else {
            found = Some(own);
            continue;
        };
        let widest = if swing.1 > best.swing.1 {
            swing
        } else {
            best.swing
        };
        if nominal(upper, section) > nominal(best.upper, section) {
            *best = own;
        }
        best.swing = widest;
    }
    found
}
