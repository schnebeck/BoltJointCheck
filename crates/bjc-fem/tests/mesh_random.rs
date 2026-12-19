// BoltJointCheck - crates/bjc-fem/tests/mesh_random.rs
// Random joints either mesh and pass the check or are refused by name.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#[path = "common/random.rs"]
mod random;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use bjc_fem::{mesh_joint, MeshSettings};
use random::{joint, Dice};

const CASES: usize = 120;
const SECONDS_PER_CASE: u64 = 30;

#[test]
fn random_joints_mesh_or_are_refused_by_name_within_the_time_bound() {
    let mut dice = Dice(20_261_208);
    let mut outcomes: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut slowest = 0.0_f64;
    let mut largest = 0;
    for case in 0..CASES {
        let joint = joint(case, &mut dice);
        let mut settings = MeshSettings::coarse(&joint);
        settings.node_limit = 120_000;
        settings.time_limit = Duration::from_secs(10);
        let started = Instant::now();
        let outcome = mesh_joint(&joint, &settings);
        let seconds = started.elapsed().as_secs_f64();
        slowest = slowest.max(seconds);
        assert!(
            seconds < SECONDS_PER_CASE as f64,
            "case {case} took {seconds:.1} s"
        );
        let name = match &outcome {
            Ok(mesh) => {
                assert!(mesh.report.nodes <= settings.node_limit, "case {case}");
                assert!(
                    mesh.report.aspect.is_finite() && mesh.report.plan_angle > 0.0,
                    "case {case}"
                );
                largest = largest.max(mesh.report.nodes);
                if mesh.report.coarsened {
                    "meshed after coarsening"
                } else {
                    "meshed"
                }
            }
            Err(finding) => {
                assert_ne!(finding.name(), "internal", "case {case}: {finding:?}");
                if !["body_size", "bolt_size"].contains(&finding.name()) {
                    let shape = joint.bodies[0].shape;
                    println!(
                        "case {case}, {shape:?}, {:?}: {finding:?}",
                        joint.patterns[0].layout.kind()
                    );
                }
                finding.name()
            }
        };
        *outcomes.entry(name).or_insert(0) += 1;
        if case % 20 == 19 {
            println!("{} of {CASES} cases done", case + 1);
        }
    }
    println!(
        "outcomes of {CASES} cases: {outcomes:?}; slowest {slowest:.2} s, largest {largest} nodes"
    );
    let meshed = outcomes.get("meshed").copied().unwrap_or(0)
        + outcomes
            .get("meshed after coarsening")
            .copied()
            .unwrap_or(0);
    assert!(meshed * 2 >= CASES, "only {meshed} of {CASES} cases meshed");
    for refused in ["body_size", "bolt_size"] {
        assert!(
            outcomes.contains_key(refused),
            "no case was refused as {refused}"
        );
    }
}

#[test]
fn the_same_random_joint_meshes_alike() {
    let build = || {
        let mut dice = Dice(7);
        let joint = joint(1, &mut dice);
        mesh_joint(&joint, &MeshSettings::coarse(&joint))
    };
    let [first, second] = [build(), build()];
    match (first, second) {
        (Ok(first), Ok(second)) => {
            assert_eq!(first.nodes, second.nodes);
            assert_eq!(first.elements, second.elements);
        }
        (first, second) => assert_eq!(first.err(), second.err()),
    }
}
