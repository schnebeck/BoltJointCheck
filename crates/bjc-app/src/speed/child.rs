// BoltJointCheck - crates/bjc-app/src/speed/child.rs
// One run of the speed test in a process of its own.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Started as `boltjointcheck --speed-run <card> <single>` with `0` or `1` for each
//! switch; the thread count comes in `BJC_FEM_THREADS`. The run prints
//! one fact per line on standard output, a keyword first; the trace of the
//! solver goes to standard error.

use std::ffi::OsString;
use std::time::Instant;

use bjc_core::fem::{BoltModel, MeshLevel};
use bjc_core::model::Joint;
use bjc_fem::{accel, analyse, BoltMode, Options};

use crate::acceleration::Acceleration;
use crate::samples;

/// Command line flag of one run.
pub const FLAG: &str = "--speed-run";

/// The switches of a run when the command line asks for one.
pub fn requested(arguments: &[OsString]) -> Option<Acceleration> {
    let at = arguments.iter().position(|argument| argument == FLAG)?;
    let switch = |offset: usize| arguments.get(at + offset).is_some_and(|word| word == "1");
    Some(Acceleration {
        card: switch(1),
        single: switch(2),
        threads: None,
    })
}

/// The joint of the test: the flange sample with the solid bolt and the
/// fine mesh.
pub fn joint() -> Option<Joint> {
    let mut joint = samples::FLANGE.project().ok()?.joint;
    joint.fem.bolt = BoltModel::Solid;
    joint.fem.mesh = MeshLevel::Fine;
    Some(joint)
}

/// Calculates the test joint with `switches` and prints the facts; the
/// exit status is zero with a result.
pub fn run(switches: Acceleration) -> i32 {
    switches.apply();
    let card = accel::device().map(|device| device.name().to_string());
    for line in accel::search_record() {
        println!("search {line}");
    }
    println!("card {}", card.as_deref().unwrap_or("-"));
    let Some(joint) = joint() else {
        println!("failure sample");
        return 2;
    };
    let options = Options {
        mode: BoltMode::Solid,
        ..Options::default()
    };
    let start = Instant::now();
    let analysis = match analyse(&joint, &options) {
        Ok(analysis) => analysis,
        Err(finding) => {
            println!("failure {finding:?}");
            return 1;
        }
    };
    let sizes = &analysis.sizes;
    println!("unknowns {}", sizes.unknowns);
    println!("threads {}", sizes.threads);
    println!("rounds {}", sizes.rounds[0] + sizes.rounds[1]);
    println!("factor {:.3}", sizes.factor_seconds);
    println!("total {:.3}", start.elapsed().as_secs_f64());
    for bolt in &analysis.bolts {
        println!(
            "bolt {} {:.6e} {:.6e} {:.6e}",
            bolt.name.replace(' ', "_"),
            bolt.force,
            bolt.bending,
            bolt.residual_clamp
        );
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_reads_both_switches() {
        let words: Vec<OsString> = ["boltjointcheck", FLAG, "1", "0"]
            .iter()
            .map(Into::into)
            .collect();
        let switches = requested(&words).unwrap();
        assert!(switches.card && !switches.single);
        assert!(requested(&words[..1]).is_none());
    }

    #[test]
    fn test_joint_is_the_fine_solid_flange() {
        let joint = joint().unwrap();
        assert_eq!(joint.fem.bolt, BoltModel::Solid);
        assert_eq!(joint.fem.mesh, MeshLevel::Fine);
    }
}
