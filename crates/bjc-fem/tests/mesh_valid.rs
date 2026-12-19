// BoltJointCheck - crates/bjc-fem/tests/mesh_valid.rs
// Qualification of the mesher: every joint the input checks accept meshes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#[path = "common/valid.rs"]
mod valid;

use std::time::Instant;

use bjc_core::model::Joint;
use bjc_fem::{mesh_joint, MeshSettings};
use valid::{joint, Dice};

const CASES: usize = 200;
const LONG_SEEDS: u64 = 10;
const LONG_CASES: usize = 400;
/// Drafts the generator may spend on one accepted joint.
const TRIES: usize = 200;
const SECONDS_PER_MESH: f64 = 60.0;

/// Largest values over a run.
#[derive(Debug, Default)]
struct Extremes {
    meshes: usize,
    coarsened: usize,
    /// Meshes that stay above the node ceiling of their level.
    above: usize,
    cut: usize,
    seconds: f64,
    nodes: usize,
    aspect: f64,
}

fn levels(joint: &Joint) -> [(&'static str, MeshSettings); 2] {
    [
        ("coarse", MeshSettings::coarse(joint)),
        ("fine", MeshSettings::fine(joint)),
    ]
}

/// Meshes `cases` accepted joints of the seed on both levels. Every mesh
/// has passed the check of the mesher; a refusal fails the run.
fn qualify(seed: u64, cases: usize, extremes: &mut Extremes) {
    let mut dice = Dice(seed);
    for case in 0..cases {
        let joint = joint(&mut dice, TRIES).expect("an accepted joint");
        for (level, settings) in levels(&joint) {
            let started = Instant::now();
            let outcome = mesh_joint(&joint, &settings);
            let seconds = started.elapsed().as_secs_f64();
            let mesh = match outcome {
                Ok(mesh) => mesh,
                Err(finding) => panic!("seed {seed}, case {case}, {level}: {finding:?}"),
            };
            let report = &mesh.report;
            assert!(report.nodes <= settings.node_limit, "case {case}, {level}");
            assert!(seconds < SECONDS_PER_MESH, "case {case}, {level}");
            extremes.meshes += 1;
            extremes.coarsened += usize::from(report.coarsened);
            extremes.above += usize::from(report.above.is_some());
            extremes.cut += usize::from(!report.cut.is_empty());
            extremes.seconds = extremes.seconds.max(seconds);
            extremes.nodes = extremes.nodes.max(report.nodes);
            extremes.aspect = extremes.aspect.max(report.aspect);
        }
    }
}

#[test]
fn every_accepted_joint_meshes_on_both_levels() {
    let mut extremes = Extremes::default();
    qualify(20_261_209, CASES, &mut extremes);
    println!("{CASES} joints: {extremes:?}");
    assert_eq!(extremes.meshes, 2 * CASES);
}

#[test]
#[ignore = "long run over several seeds"]
fn every_accepted_joint_of_many_seeds_meshes_on_both_levels() {
    let mut extremes = Extremes::default();
    for seed in 1..=LONG_SEEDS {
        qualify(seed, LONG_CASES, &mut extremes);
        println!("seed {seed} of {LONG_SEEDS} done: {extremes:?}");
    }
    assert_eq!(extremes.meshes, 2 * LONG_CASES * LONG_SEEDS as usize);
}

#[test]
fn the_same_accepted_joint_meshes_alike() {
    let mut dice = Dice(5);
    for _ in 0..6 {
        let joint = joint(&mut dice, TRIES).expect("an accepted joint");
        let settings = MeshSettings::coarse(&joint);
        let first = mesh_joint(&joint, &settings).expect("first mesh");
        let second = mesh_joint(&joint, &settings).expect("second mesh");
        assert_eq!(first.nodes, second.nodes);
        assert_eq!(first.elements, second.elements);
        assert_eq!(first.report.cut, second.report.cut);
    }
}
