// MCalc - crates/mcalc-fem/tests/tet_valid.rs
// Random accepted joints, some with an adjoining structure, through the
// free tetrahedral mesher on both levels: every joint meshes or is refused
// within the time bound by a finding its geometry justifies; the analysis
// then meshes the refused joint with the extruding mesher.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#[path = "common/drawn.rs"]
mod drawn;
#[path = "common/valid.rs"]
mod valid;

use std::collections::BTreeMap;
use std::ops::Range;
use std::time::Instant;

use drawn::next;
use mcalc_core::fem::MeshLevel;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_fem::tet::build::tet_mesh;
use mcalc_fem::tet::justify::{judge, Verdict};
use valid::Dice;

const CASES: usize = 6;
const LONG_CASES: usize = 400;
const SECONDS_PER_MESH: f64 = 60.0;

/// Every refusal is justified by the geometry of its joint or a known limit
/// of the mesher (see `tet::justify`); any other counts as wrong.
fn named(tally: &Tally) -> bool {
    tally.refused.keys().all(|name| !name.starts_with("wrong"))
}

fn describe(joint: &Joint) -> String {
    let bodies: Vec<String> = joint
        .bodies
        .iter()
        .map(|body| {
            let structure = if body.adjoining.is_some() { "+S" } else { "" };
            format!(
                "{:?} {:.3}x{:.3} t{:.3}{structure}",
                body.shape, body.size_a, body.size_b, body.thickness
            )
        })
        .collect();
    let kind = &joint.fasteners[0];
    let sunk = if kind.counterbore.is_some() {
        " sunk"
    } else {
        ""
    };
    format!(
        "{bodies:?}, d {:.3}, {:?}, {} bolts{sunk}",
        kind.diameter,
        joint.assembly.joint_kind,
        joint.bolts().len()
    )
}

/// Writes a refused joint as a project file for a later look, into the
/// folder `MCALC_TET_KEEP` names; without it nothing is written.
fn keep(joint: &Joint, name: &str) {
    let Some(folder) = std::env::var_os("MCALC_TET_KEEP") else {
        return;
    };
    let folder = std::path::PathBuf::from(folder);
    let written = std::fs::create_dir_all(&folder).and_then(|()| {
        let text = Project::new(joint.clone(), Vec::new())
            .to_text()
            .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
        std::fs::write(folder.join(format!("{name}.mcalc")), text)
    });
    if let Err(error) = written {
        println!("{name}: not kept, {error}");
    }
}

#[derive(Debug, Default)]
struct Tally {
    meshes: usize,
    structures: usize,
    seconds: f64,
    nodes: usize,
    refused: BTreeMap<String, usize>,
}

/// Cases of the long run that are meshed: all of them, or those from the
/// first number `MCALC_TET_CASES` gives up to before the second. The other
/// cases are only drawn, so every case keeps its joint.
fn chosen(cases: usize) -> Range<usize> {
    let given: Vec<usize> = std::env::var("MCALC_TET_CASES")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|word| word.parse().ok())
        .collect();
    match given[..] {
        [from, to] => from..to.min(cases),
        _ => 0..cases,
    }
}

fn qualify(seed: u64, cases: usize, meshed: Range<usize>, tally: &mut Tally) {
    let mut dice = Dice(seed);
    for case in 0..cases {
        let mut joint = next(&mut dice).expect("an accepted joint");
        if !meshed.contains(&case) {
            continue;
        }
        let carried = joint.bodies.iter().any(|body| body.adjoining.is_some());
        tally.structures += usize::from(carried);
        for level in MeshLevel::ALL {
            joint.fem.mesh = level;
            let started = Instant::now();
            let outcome = tet_mesh(&joint);
            let seconds = started.elapsed().as_secs_f64();
            tally.seconds = tally.seconds.max(seconds);
            if seconds >= SECONDS_PER_MESH {
                println!("seed {seed} case {case} {level:?}: {}", describe(&joint));
            }
            match outcome {
                Ok(mesh) => {
                    tally.meshes += 1;
                    tally.nodes = tally.nodes.max(mesh.nodes.len());
                }
                Err(finding) => {
                    println!(
                        "seed {seed} case {case} {level:?}: {finding:?} in {seconds:.2} s; {}",
                        describe(&joint)
                    );
                    let name = match judge(&joint, &finding) {
                        Verdict::Justified => finding.name().to_string(),
                        Verdict::Limitation => format!("limitation {}", finding.name()),
                        Verdict::Wrong => format!("wrong {}", finding.name()),
                    };
                    *tally.refused.entry(name).or_insert(0) += 1;
                    keep(&joint, &format!("{seed}-{case}-{level:?}"));
                }
            }
            assert!(
                seconds < SECONDS_PER_MESH,
                "seed {seed} case {case} {level:?}: {seconds:.1} s"
            );
        }
        if case % 20 == 19 {
            println!("seed {seed}: {} of {cases} cases, {tally:?}", case + 1);
        }
    }
}

#[test]
fn accepted_joints_mesh_with_tetrahedra_or_are_refused_by_name() {
    let mut tally = Tally::default();
    qualify(20_261_210, CASES, 0..CASES, &mut tally);
    println!("{CASES} joints: {tally:?}");
    assert!(named(&tally), "{tally:?}");
}

#[test]
#[ignore = "long run over many joints"]
fn many_accepted_joints_mesh_with_tetrahedra_or_are_refused_by_name() {
    let mut tally = Tally::default();
    qualify(1, LONG_CASES, chosen(LONG_CASES), &mut tally);
    println!("{LONG_CASES} joints: {tally:?}");
    assert!(named(&tally), "{tally:?}");
}
