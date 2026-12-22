// BoltJointCheck - crates/bjc-fem/src/slip_mode.rs
// The way an interface would slip under the working loads, and the friction along it at every bolt.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! An interface slips as two rigid faces: a shift in its plane and a turn
//! about its normal, v(x, z) = (a - turn z, b + turn x). The shear the
//! working loads add to the closed pairs, less the shear under preload,
//! drives it with the work rate D(v) = sum of tau v A, and full friction
//! holds it with C(v) = sum of mu p |v| A. The slip that the loads really
//! drive is the one with the least C / D: every other one promises a
//! higher limit than the interface has (upper bound theorem of plastic
//! limit analysis). A transverse force alone gives a shift, a torque about
//! a central bolt a turn about it, a torque on a bolt pattern a turn about
//! its middle.
//!
//! C is convex and D linear in the three parameters, so the least ratio
//! comes from weighted least squares: with the weights w = mu p A / |v| of
//! the last motion the next one solves M(w) v = d, with d the force and
//! the moment of the added shear. The first motion takes the areas as
//! weights, which is the rigid motion nearest to the added shear.
//!
//! Along that motion every bolt gets two sums over its pairs: the work
//! rate of the added shear, sum of tau v A, and that of full friction,
//! sum of mu p |v| A. Their ratio is how much of its friction the
//! interface at the bolt uses for the loads.

use fem_contact::Pair;

/// Rigid slip of one interface in its plane, in the units of shear stress.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SlipMode {
    pub a: f64,
    pub b: f64,
    pub turn: f64,
}

impl SlipMode {
    /// Velocity of the slip at a place, along x and z.
    pub fn at(&self, place: [f64; 3]) -> [f64; 2] {
        [self.a - self.turn * place[2], self.b + self.turn * place[0]]
    }
}

/// Shear the working loads add to a pair, along x and z.
fn added(before: &[f64; 3], after: &[f64; 3]) -> [f64; 2] {
    [after[1] - before[1], after[2] - before[2]]
}

/// Steps towards the slip with the least use of friction at most, and the
/// relative change of the ratio that ends them.
const STEPS: usize = 60;
const STEADY: f64 = 1e-6;
/// Least speed of a pair in the weights over the largest one.
const SLOWEST: f64 = 1e-6;

/// A closed pair of one interface: place, area, limit of its shear force
/// and the shear stress the loads add.
struct Held {
    place: [f64; 3],
    area: f64,
    limit: f64,
    shear: [f64; 2],
}

/// The rigid motion M(w) v = d for the pairs with the weights `weight`.
fn solve(held: &[Held], weight: impl Fn(&Held) -> f64) -> SlipMode {
    // Weight, first moments and polar moment; force and moment of the shear.
    let mut sum = [0.0_f64; 7];
    for pair in held {
        let [x, _, z] = pair.place;
        let [along, across] = pair.shear;
        let (own, area) = (weight(pair), pair.area);
        let parts = [
            own,
            own * x,
            own * z,
            own * (x * x + z * z),
            area * along,
            area * across,
            area * (x * across - z * along),
        ];
        for (total, part) in sum.iter_mut().zip(parts) {
            *total += part;
        }
    }
    let [whole, x, z, polar, along, across, moment] = sum;
    if whole <= 0.0 {
        return SlipMode::default();
    }
    let own = polar - (x * x + z * z) / whole;
    let turn = if own > 0.0 {
        (moment + (z * along - x * across) / whole) / own
    } else {
        0.0
    };
    SlipMode {
        a: (along + z * turn) / whole,
        b: (across - x * turn) / whole,
        turn,
    }
}

fn speed(mode: &SlipMode, pair: &Held) -> f64 {
    let [along, across] = mode.at(pair.place);
    along.hypot(across)
}

/// Full friction over the demand of the loads along the motion.
fn ratio(held: &[Held], mode: &SlipMode) -> f64 {
    let mut rates = [0.0_f64; 2];
    for pair in held {
        let [along, across] = mode.at(pair.place);
        rates[0] += pair.limit * along.hypot(across);
        rates[1] += pair.area * (pair.shear[0] * along + pair.shear[1] * across);
    }
    rates[0] / rates[1]
}

/// The slip with the least ratio of friction to demand.
fn weakest(held: &[Held]) -> SlipMode {
    let mut found = solve(held, |pair| pair.area);
    let mut least = ratio(held, &found);
    for _ in 0..STEPS {
        let fastest = held.iter().map(|pair| speed(&found, pair));
        let slowest = SLOWEST * fastest.fold(0.0, f64::max);
        if !(slowest > 0.0 && least.is_finite() && least > 0.0) {
            break;
        }
        let next = solve(held, |pair| pair.limit / speed(&found, pair).max(slowest));
        let now = ratio(held, &next);
        if !(now.is_finite() && now > 0.0 && now < least) {
            break;
        }
        let gain = 1.0 - now / least;
        (found, least) = (next, now);
        if gain < STEADY {
            break;
        }
    }
    found
}

/// The slip of every interface from the added shear of its closed pairs.
pub fn fit(
    nodes: &[[f64; 3]],
    pairs: &[Pair],
    closed: &[bool],
    stresses: [&[[f64; 3]]; 2],
    interfaces: usize,
) -> Vec<SlipMode> {
    let mut held: Vec<Vec<Held>> = (0..interfaces).map(|_| Vec::new()).collect();
    for (index, pair) in pairs.iter().enumerate() {
        if !closed[index] || pair.group >= interfaces {
            continue;
        }
        held[pair.group].push(Held {
            place: nodes[pair.lower],
            area: pair.area,
            limit: pair.friction * stresses[1][index][0].max(0.0) * pair.area,
            shear: added(&stresses[0][index], &stresses[1][index]),
        });
    }
    held.iter().map(|own| weakest(own)).collect()
}

/// Work rate of the added shear and of full friction along the slip, for
/// every bolt and interface; `owners` names the bolt of every pair.
pub fn rates(
    nodes: &[[f64; 3]],
    pairs: &[Pair],
    closed: &[bool],
    stresses: [&[[f64; 3]]; 2],
    modes: &[SlipMode],
    owners: (&[usize], usize),
) -> Vec<Vec<[f64; 2]>> {
    let (owner, bolts) = owners;
    let mut found = vec![vec![[0.0; 2]; modes.len()]; bolts];
    for (index, pair) in pairs.iter().enumerate() {
        if !closed[index] || pair.group >= modes.len() {
            continue;
        }
        let speed = modes[pair.group].at(nodes[pair.lower]);
        let shear = added(&stresses[0][index], &stresses[1][index]);
        let pressure = stresses[1][index][0];
        let rate = &mut found[owner[index]][pair.group];
        rate[0] += (shear[0] * speed[0] + shear[1] * speed[1]) * pair.area;
        rate[1] += pair.friction * pressure * speed[0].hypot(speed[1]) * pair.area;
    }
    found
}

#[cfg(test)]
#[path = "slip_mode_tests.rs"]
mod tests;
