// BoltJointCheck - crates/bjc-fem/src/pair_count.rs
// Node pairs of the interfaces around every bolt, a measure of how finely the mesh resolves them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every node pair of an interface belongs to the bolt whose axis lies
//! nearest to it in plan, as for the clamp force at the bolt (see
//! `bolt_clamp`). The pressure of those pairs gives the clamp force, its
//! change F_PA and the residual clamp force at the bolt; with few pairs
//! these sums depend on where the nodes happen to lie. The measure is the
//! fewest pairs a bolt has in one of the interfaces it clamps.

use fem_contact::Pair;

use crate::fem_bolts::FemBolt;

/// The fewest pairs of one interface around one bolt, over the bolts and
/// the interfaces each of them has pairs in; zero without either.
pub fn fewest_pairs(
    nodes: &[[f64; 3]],
    axes: &[[f64; 2]],
    pairs: &[Pair],
    interfaces: usize,
) -> usize {
    if axes.is_empty() || interfaces == 0 {
        return 0;
    }
    let mut counts = vec![vec![0usize; interfaces]; axes.len()];
    let distance =
        |axis: &[f64; 2], place: [f64; 3]| (axis[0] - place[0]).hypot(axis[1] - place[2]);
    for pair in pairs.iter().filter(|pair| pair.group < interfaces) {
        let place = nodes[pair.lower];
        let mut owner = 0;
        for (index, axis) in axes.iter().enumerate() {
            if distance(axis, place) < distance(&axes[owner], place) {
                owner = index;
            }
        }
        counts[owner][pair.group] += 1;
    }
    let held = counts.iter().flatten().copied().filter(|count| *count > 0);
    held.min().unwrap_or(0)
}

/// The same for the bolts of the model.
pub(crate) fn at_bolts(
    nodes: &[[f64; 3]],
    bolts: &[FemBolt],
    pairs: &[Pair],
    interfaces: usize,
) -> usize {
    let axes: Vec<[f64; 2]> = bolts
        .iter()
        .map(|bolt| [bolt.foot[0], bolt.foot[2]])
        .collect();
    fewest_pairs(nodes, &axes, pairs, interfaces)
}
