// BoltJointCheck - crates/bjc-fem/examples/free_share.rs
// Counts how many accepted random joints the free tetrahedral mesher meshes
// on both levels, and by which finding it refuses the others.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: free_share [seed] [cases]
//! Defaults: seed 1, 400 joints, each meshed coarse and fine. Progress is
//! printed every 20 joints; a refusal prints its case, level and finding.

#[path = "../tests/common/valid.rs"]
mod valid;

use std::collections::BTreeMap;
use std::time::Instant;

use bjc_core::fem::MeshLevel;
use bjc_fem::tet::build::tet_mesh;
use valid::{joint, Dice};

/// Drafts the generator may spend on one accepted joint, as in the
/// qualification test of the mesher.
const TRIES: usize = 200;

fn argument(index: usize, default: u64) -> u64 {
    std::env::args()
        .nth(index)
        .and_then(|text| text.parse().ok())
        .unwrap_or(default)
}

fn main() {
    let seed = argument(1, 1);
    let cases = argument(2, 400) as usize;
    let mut dice = Dice(seed);
    let mut refusals: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut meshed = 0;
    let started = Instant::now();
    for case in 0..cases {
        let mut joint = joint(&mut dice, TRIES).expect("an accepted joint");
        for level in [MeshLevel::Coarse, MeshLevel::Fine] {
            joint.fem.mesh = level;
            match tet_mesh(&joint) {
                Ok(_) => meshed += 1,
                Err(finding) => {
                    println!("case {case}, {level:?}: {finding:?}");
                    *refusals.entry(finding.name()).or_insert(0) += 1;
                }
            }
        }
        if case % 20 == 19 {
            let seconds = started.elapsed().as_secs_f64();
            println!("{} of {cases} joints, {seconds:.0} s", case + 1);
        }
    }
    println!(
        "seed {seed}: free mesher meshed {meshed} of {} meshes; refused {refusals:?}",
        2 * cases
    );
}
