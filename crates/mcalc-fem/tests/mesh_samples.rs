// MCalc - crates/mcalc-fem/tests/mesh_samples.rs
// The sample joints mesh, pass the mesh check and mesh alike every time.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{has_errors, validate};
use mcalc_fem::{mesh_joint, MeshSettings};

const SAMPLES: [&str; 7] = [
    "bolt-pattern",
    "bolt-row",
    "flange-circle",
    "vdi-2230-1-b1",
    "vdi-2230-1-b2",
    "Verbindung",
    "countersunk-cover",
];

/// The joint of a sample file; `None` for a file that is absent or whose
/// joint does not pass the input checks.
fn sample(name: &str) -> Option<Joint> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join(format!("{name}.mcalc"))).ok()?;
    (!has_errors(&validate(&project.joint))).then_some(project.joint)
}

#[test]
fn every_valid_sample_meshes_and_passes_the_check() {
    let mut meshed = 0;
    for name in SAMPLES {
        let Some(joint) = sample(name) else {
            println!("{name}: skipped, the joint is absent or does not validate");
            continue;
        };
        let mesh = mesh_joint(&joint, &MeshSettings::coarse(&joint))
            .unwrap_or_else(|finding| panic!("{name}: {finding:?}"));
        let report = &mesh.report;
        println!(
            "{name}: {} nodes, {} elements, angle {:.1}, aspect {:.1}, circles {:?}, {:.2} s",
            report.nodes,
            report.elements,
            report.plan_angle,
            report.aspect,
            report.circle_effect,
            report.seconds
        );
        assert!(!report.coarsened, "{name} was coarsened");
        assert_eq!(mesh.interfaces.len(), joint.bodies.len() - 1);
        assert_eq!(mesh.bolts.len(), joint.bolts().len());
        for sets in &mesh.bolts {
            assert!(!sets.head.is_empty());
            assert!(sets.nut.is_empty() != sets.thread.is_empty());
            assert!(sets.walls.iter().all(|wall| !wall.is_empty()));
        }
        for faces in &mesh.faces {
            assert!(!faces.bottom.is_empty() && !faces.top.is_empty() && !faces.outer.is_empty());
        }
        meshed += 1;
    }
    assert!(meshed >= 5, "only {meshed} samples meshed");
}

#[test]
fn the_same_joint_gives_the_same_mesh() {
    let joint = sample("flange-circle").expect("flange sample");
    let settings = MeshSettings::coarse(&joint);
    let first = mesh_joint(&joint, &settings).expect("first mesh");
    let second = mesh_joint(&joint, &settings).expect("second mesh");
    assert_eq!(first.nodes, second.nodes);
    assert_eq!(first.elements, second.elements);
    assert_eq!(first.interfaces, second.interfaces);
    assert_eq!(first.bolts, second.bolts);
}

#[test]
fn every_mesh_size_keeps_the_volume_of_the_true_circles() {
    let joint = sample("flange-circle").expect("flange sample");
    let coarse = mesh_joint(&joint, &MeshSettings::coarse(&joint)).expect("coarse mesh");
    let fine = mesh_joint(&joint, &MeshSettings::fine(&joint)).expect("fine mesh");
    assert!(fine.report.nodes > coarse.report.nodes);
    let effects = coarse
        .report
        .circle_effect
        .iter()
        .chain(&fine.report.circle_effect);
    assert!(effects.into_iter().all(|effect| effect.abs() < 1e-8));
}

#[test]
fn a_node_limit_coarsens_and_then_refuses_by_name() {
    let joint = sample("flange-circle").expect("flange sample");
    let mut settings = MeshSettings::coarse(&joint);
    settings.node_target = None;
    let free = mesh_joint(&joint, &settings).expect("mesh without limit");
    // The first step of coarsening does not yet lower the node count of
    // this sample; the second one does.
    let coarser = mesh_joint(&joint, &settings.coarser().coarser()).expect("coarser mesh");
    assert!(coarser.report.nodes < free.report.nodes);
    settings.node_limit = (free.report.nodes + coarser.report.nodes) / 2;
    let eased = mesh_joint(&joint, &settings).expect("coarsened mesh");
    assert!(eased.report.coarsened);
    assert!(eased.report.nodes <= settings.node_limit);
    settings.node_limit = 500;
    let refused = mesh_joint(&joint, &settings).expect_err("refusal");
    assert_eq!(refused.name(), "node_limit");
}
