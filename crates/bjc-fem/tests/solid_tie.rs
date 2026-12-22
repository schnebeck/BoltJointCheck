// BoltJointCheck - crates/bjc-fem/tests/solid_tie.rs
// The ties of a solid bolt pass on force and moment.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use bjc_core::fem::BoltModel;
use bjc_core::project::Project;
use bjc_fem::solid_tie::{faces_in, ties};
use bjc_fem::{analyse, BoltMode, Options};

/// Largest relative gap in the equilibrium of a joint with a solid bolt.
const BALANCED: f64 = 0.01;

/// A ten-node tetrahedron with mid-side nodes in the middle of the edges.
fn element() -> Vec<[f64; 3]> {
    let mut nodes = vec![
        [0.0, 0.0, 0.0],
        [4.0, 0.3, 0.0],
        [0.5, 3.0, 0.2],
        [0.4, 0.6, 3.5],
    ];
    for [one, other] in [[0, 1], [1, 2], [2, 0], [0, 3], [1, 3], [2, 3]] {
        let middle = std::array::from_fn(|axis| 0.5 * (nodes[one][axis] + nodes[other][axis]));
        nodes.push(middle);
    }
    // An edge on a circle: its middle lies off the chord.
    nodes[5] = [nodes[5][0] + 0.3, nodes[5][1] + 0.4, nodes[5][2]];
    nodes
}

/// The holders of a tied node reproduce its place. Every rigid motion of
/// bolt and plate then leaves the springs without force, wherever the node
/// lies beside the face.
#[test]
fn the_holders_of_a_tied_node_reproduce_its_place() {
    let whole: [usize; 10] = std::array::from_fn(|place| place);
    let base = element();
    let faces = faces_in(&[whole], &[0, 1, 2, 4, 5, 6], base.len());
    assert_eq!(faces.len(), 1);
    for place in [[1.0, 0.8, -0.6], [1.2, 0.9, 0.5], [2.0, -0.7, 0.1]] {
        let mut nodes = base.clone();
        nodes.push(place);
        let found = ties(&nodes, &faces, &[10], 2.0);
        assert_eq!(found.len(), 1);
        let total: f64 = found[0].holders().iter().map(|(_, weight)| weight).sum();
        assert!((total - 1.0).abs() < 1e-12);
        for axis in 0..3 {
            let sum: f64 = found[0]
                .holders()
                .iter()
                .map(|(node, weight)| weight * nodes[*node][axis])
                .sum();
            assert!((sum - place[axis]).abs() < 1e-12, "{place:?}: {sum}");
        }
    }
}

/// Example B3 passes its torque on by friction; a tie that held a moment
/// of its own would keep a part of it.
#[test]
fn a_torque_reaches_the_other_side_in_full() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let project = Project::load(&root.join("samples/vdi-2230-1-b3.bjc")).expect("sample");
    let mut joint = project.joint;
    joint.fem.bolt = BoltModel::Solid;
    let options = Options {
        mode: BoltMode::Solid,
        ..Options::default()
    };
    let found = analyse(&joint, &options).expect("result");
    let balance = found.balance.expect("balance");
    assert!(balance.deviation < BALANCED, "{balance:?}");
}
