// BoltJointCheck - crates/bjc-fem/src/seal_share.rs
// Shares of the ring force that the nodes of a groove take.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A node takes the part of the centre line that lies nearer to it than to
//! its neighbours around the groove, so nodes that crowd next to a bolt
//! take no more force together than the same length elsewhere. The floor
//! and the face above get different nodes; the forces on the floor are
//! adjusted by a factor that varies linearly across the plan until their
//! sum and their moments equal those of the face above. The ring then
//! pushes the bodies apart and turns none of them.

use std::f64::consts::TAU;

/// Place of a node in the plan, from the centre of the groove.
pub type Arm = [f64; 2];

/// Share of the centre line that every node stands for; the sum is one.
pub fn around(arms: &[Arm]) -> Vec<f64> {
    let angle = |at: usize| arms[at][1].atan2(arms[at][0]);
    let mut order: Vec<usize> = (0..arms.len()).collect();
    order.sort_by(|one, other| angle(*one).total_cmp(&angle(*other)));
    let count = order.len();
    let mut shares = vec![0.0; count];
    for (place, node) in order.iter().enumerate() {
        let next = order[(place + 1) % count];
        let turn = if place + 1 == count { TAU } else { 0.0 };
        let gap = angle(next) + turn - angle(*node);
        shares[*node] += gap / (2.0 * TAU);
        shares[next] += gap / (2.0 * TAU);
    }
    shares
}

/// Sum of the forces and their moments, as force times arm.
pub fn resultant(arms: &[Arm], forces: &[f64]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for (arm, force) in arms.iter().zip(forces) {
        sum[0] += force;
        sum[1] += force * arm[0];
        sum[2] += force * arm[1];
    }
    sum
}

fn determinant(m: [[f64; 3]; 3]) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// The forces times a factor linear in the arm, so that they have the
/// resultant `wanted`. Nodes on one line cannot carry every moment; then
/// only the sum is met.
pub fn adjusted(arms: &[Arm], forces: &[f64], wanted: [f64; 3]) -> Vec<f64> {
    let total: f64 = forces.iter().sum();
    if total <= 0.0 {
        return vec![0.0; forces.len()];
    }
    let base = |arm: &Arm| [1.0, arm[0], arm[1]];
    let mut system = [[0.0; 3]; 3];
    for (arm, force) in arms.iter().zip(forces) {
        let base = base(arm);
        for row in 0..3 {
            for column in 0..3 {
                system[row][column] += force * base[row] * base[column];
            }
        }
    }
    let whole = determinant(system);
    let size = system[0][0] * system[1][1] * system[2][2];
    if whole.abs() <= 1e-9 * size.abs() || !whole.is_finite() {
        return forces
            .iter()
            .map(|force| force * wanted[0] / total)
            .collect();
    }
    let factors: [f64; 3] = std::array::from_fn(|place| {
        let mut changed = system;
        for row in 0..3 {
            changed[row][place] = wanted[row];
        }
        determinant(changed) / whole
    });
    let factor = |arm: &Arm| {
        let base = base(arm);
        (0..3)
            .map(|place| factors[place] * base[place])
            .sum::<f64>()
    };
    arms.iter()
        .zip(forces)
        .map(|(arm, force)| force * factor(arm))
        .collect()
}
