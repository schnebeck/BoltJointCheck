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
//! working loads add to every closed pair, less the shear under preload,
//! points the way: the rigid motion nearest to it in the least squares
//! sense over the closed area is the slip the loads drive. A transverse
//! force alone gives a shift, a torque about a central bolt a turn about
//! it, a torque on a bolt pattern a turn about its middle.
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

/// The slip of every interface from the added shear of its closed pairs.
pub fn fit(
    nodes: &[[f64; 3]],
    pairs: &[Pair],
    closed: &[bool],
    stresses: [&[[f64; 3]]; 2],
    interfaces: usize,
) -> Vec<SlipMode> {
    // Area, first moments, polar moment, shear sums and its moment.
    let mut sums = vec![[0.0_f64; 7]; interfaces];
    for (index, pair) in pairs.iter().enumerate() {
        if !closed[index] || pair.group >= interfaces {
            continue;
        }
        let [x, _, z] = nodes[pair.lower];
        let [along, across] = added(&stresses[0][index], &stresses[1][index]);
        let area = pair.area;
        let sum = &mut sums[pair.group];
        sum[0] += area;
        sum[1] += area * x;
        sum[2] += area * z;
        sum[3] += area * (x * x + z * z);
        sum[4] += area * along;
        sum[5] += area * across;
        sum[6] += area * (x * across - z * along);
    }
    let solve = |sum: &[f64; 7]| {
        let [whole, x, z, polar, along, across, moment] = *sum;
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
    };
    sums.iter().map(solve).collect()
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
