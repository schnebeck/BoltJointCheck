// MCalc - crates/mcalc-fem/tests/joint_samples.rs
// Tests that the samples run through the joint model within a time bound.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::time::Instant;

use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::{analyse, Analysis, Options};

const SAMPLES: [&str; 6] = [
    "bolt-pattern",
    "bolt-row",
    "flange-circle",
    "vdi-2230-1-b1",
    "vdi-2230-1-b2",
    "countersunk-cover",
];

/// Upper bound of one calculation on the coarse mesh in seconds.
const BOUND: f64 = 400.0;

fn sample(name: &str) -> Joint {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let project = Project::load(&folder.join(format!("{name}.mcalc"))).expect("sample file");
    project.joint
}

/// Runs the joint; a refusal has a name, a result has a force for every bolt.
fn run(name: &str, joint: &Joint) -> Option<Analysis> {
    let started = Instant::now();
    let outcome = analyse(joint, &Options::default());
    let seconds = started.elapsed().as_secs_f64();
    assert!(seconds < BOUND, "{name}: {seconds} s");
    match outcome {
        Ok(analysis) => {
            let sound = |value: f64| value.is_finite();
            let forces = analysis.bolts.iter().all(|bolt| sound(bolt.force));
            assert!(
                forces && analysis.bolts.len() == joint.bolts().len(),
                "{name}"
            );
            println!(
                "{name}: {} nodes, rounds {:?}, {seconds:.1} s",
                analysis.sizes.nodes, analysis.sizes.rounds
            );
            Some(analysis)
        }
        Err(finding) => {
            assert!(!finding.name().is_empty());
            println!("{name}: refused as {} after {seconds:.1} s", finding.name());
            None
        }
    }
}

#[test]
fn every_sample_ends_with_a_result_or_a_named_finding() {
    let solved = |name: &&&str| run(name, &sample(name)).is_some();
    let solved = SAMPLES.iter().filter(solved).count();
    assert!(solved >= 1, "no sample was solved");
}

/// Bolts of two nominal diameters in one field are calculated together.
#[test]
fn unequal_nominal_diameters_run_in_one_field() {
    let mut joint = sample("bolt-pattern");
    let copy = joint.copy_fastener(0).expect("copy of the type");
    let smaller = joint.fasteners[copy].diameter < 10.0;
    let (diameter, pitch) = if smaller { (10.0, 1.5) } else { (8.0, 1.25) };
    joint.fasteners[copy].diameter = diameter;
    joint.fasteners[copy].pitch = pitch;
    assert!(joint.fasteners[copy].apply_standard_sizes());
    let last = joint.patterns.len() - 1;
    joint.patterns[last].fastener = copy;
    let analysis = run("bolt-pattern with two diameters", &joint).expect("result");
    assert_eq!(analysis.types.len(), 2);
}
