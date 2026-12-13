// MCalc - crates/mcalc-fem/src/bolt_clamp.rs
// Clamp force of the interfaces at every bolt, under preload and under load.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every node pair of an interface belongs to the bolt whose axis lies
//! nearest to it in plan. The clamp force at a bolt is the pressure of its
//! closed pairs times their areas. Under the preload alone it is close to
//! the preload of the bolt; under the working loads it is the residual
//! clamp force F_KR of VDI 2230 Blatt 1, and the difference of the two is
//! the change of the plate force F_PA (Blatt 1, Eq. (4)). A bolt clamps
//! several interfaces in a stack; the interface with the smallest clamp
//! force under load counts.

use fem_contact::Pair;

use crate::fem_bolts::FemBolt;
use crate::steps::Steps;

/// Clamp forces at one bolt in N.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltClamp {
    /// Residual clamp force F_KR under the working loads.
    pub residual: f64,
    /// Change of the plate force F_PA: clamp force under preload minus
    /// residual clamp force.
    pub relief: f64,
}

/// Index of the bolt nearest to the place in plan.
fn nearest(bolts: &[FemBolt], place: [f64; 3]) -> usize {
    let distance = |bolt: &FemBolt| (bolt.foot[0] - place[0]).hypot(bolt.foot[2] - place[2]);
    let mut found = 0;
    for (index, bolt) in bolts.iter().enumerate() {
        if distance(bolt) < distance(&bolts[found]) {
            found = index;
        }
    }
    found
}

/// Clamp force of every bolt and interface in one step.
fn sums(
    owners: &[usize],
    pairs: &[Pair],
    closed: &[bool],
    stresses: &[[f64; 3]],
    shape: (usize, usize),
) -> Vec<Vec<f64>> {
    let mut found = vec![vec![0.0; shape.1]; shape.0];
    for (index, pair) in pairs.iter().enumerate() {
        // Pairs under heads and nuts lie beyond the interfaces.
        if !closed[index] || pair.group >= shape.1 {
            continue;
        }
        found[owners[index]][pair.group] += stresses[index][0] * pair.area;
    }
    found
}

/// Clamp forces at every bolt, in the order of `bolts`.
pub fn bolt_clamps(
    nodes: &[[f64; 3]],
    bolts: &[FemBolt],
    pairs: &[Pair],
    steps: &Steps,
    interfaces: usize,
) -> Vec<BoltClamp> {
    if bolts.is_empty() || interfaces == 0 {
        return Vec::new();
    }
    let owners: Vec<usize> = pairs
        .iter()
        .map(|pair| nearest(bolts, nodes[pair.lower]))
        .collect();
    let shape = (bolts.len(), interfaces);
    let [first, second] = &steps.settled;
    let before = sums(&owners, pairs, &steps.closed[0], &first.stresses, shape);
    let after = sums(&owners, pairs, &steps.closed[1], &second.stresses, shape);
    let clamp = |bolt: usize| {
        let mut face = 0;
        for index in 1..interfaces {
            if after[bolt][index] < after[bolt][face] {
                face = index;
            }
        }
        BoltClamp {
            residual: after[bolt][face],
            relief: before[bolt][face] - after[bolt][face],
        }
    };
    (0..bolts.len()).map(clamp).collect()
}
