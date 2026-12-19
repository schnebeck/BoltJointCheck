// BoltJointCheck - crates/bjc-fem/tests/pair_count.rs
// Tests of the interface pairs counted around every bolt and of the refinement step of the coarse level.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_fem::contact::joint_pair;
use bjc_fem::mesh_refine::{next_share, FEWEST_PAIRS};
use bjc_fem::pair_count::fewest_pairs;

/// Pairs of interface `group` whose lower nodes are the given ones.
fn pairs(nodes: &[usize], group: usize) -> Vec<fem_contact::Pair> {
    let made = nodes
        .iter()
        .map(|node| joint_pair([*node, *node], 1.0, group, 0.1, None));
    made.collect()
}

#[test]
fn every_pair_counts_for_the_bolt_nearest_in_plan() {
    let nodes = [
        [-1.0, 0.0, 0.0],
        [-2.0, 0.0, 0.0],
        [-3.0, 0.0, 0.5],
        [9.0, 0.0, 0.0],
    ];
    let axes = [[0.0, 0.0], [10.0, 0.0]];
    assert_eq!(fewest_pairs(&nodes, &axes, &pairs(&[0, 1, 2, 3], 0), 1), 1);
    let both = [[0.0, 0.0], [-2.0, 0.0]];
    assert_eq!(fewest_pairs(&nodes, &both, &pairs(&[0, 1, 2, 3], 0), 1), 2);
}

#[test]
fn an_interface_without_pairs_at_a_bolt_does_not_count() {
    let nodes = [[0.0; 3], [10.0, 0.0, 0.0], [10.5, 0.0, 0.0]];
    let axes = [[0.0, 0.0], [10.0, 0.0]];
    let mut all = pairs(&[0, 1, 2], 0);
    all.extend(pairs(&[1, 2], 1));
    // Bolt 1 has none in interface 1; it counts with its one pair in 0.
    assert_eq!(fewest_pairs(&nodes, &axes, &all, 2), 1);
    assert_eq!(fewest_pairs(&nodes, &[], &all, 2), 0);
}

#[test]
fn a_refinement_steps_towards_the_fine_level_and_stops_there() {
    let first = next_share(0.0, FEWEST_PAIRS * 4 / 5);
    assert!(first > 0.2 && first < 1.0, "share {first}");
    assert!(next_share(first, FEWEST_PAIRS - 1) > first);
    assert_eq!(next_share(0.0, 1), 1.0);
}
