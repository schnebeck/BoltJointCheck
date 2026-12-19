// BoltJointCheck - crates/bjc-fem/tests/tapped_thread.rs
// Bolt and plates of a tapped joint against solid models of tools/fem_reference.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The case `tapped-plates` of tools/fem_reference: a round steel plate of
//! 20 mm on a steel base body of 40 mm, both of 120 mm, under an M12 with
//! 17.5 mm of engaged length. `check_tapped.py` loads the head ring and
//! the wall of the engaged length evenly, as the distributing coupling
//! does: delta_P = WALL. `check_thread.py` models the bolt in a cut thread
//! of the base body and gives the resilience between the head ring and
//! the bolt below the head: THREAD. The chain of the model leaves out the
//! tapped thread region l_M, which the mesh of the base body holds; bolt
//! and plates together then meet the cut thread within a few per cent.

use std::path::PathBuf;

use bjc_core::project::Project;
use bjc_fem::{analyse, Options};

/// Plate resilience of the reference under even loads, in 1e-6 mm/N.
const WALL: f64 = 0.428;
/// Resilience below the head with the cut thread, in 1e-6 mm/N.
const THREAD: f64 = 1.931;
/// Head of the M12, 0.5 d / (E A_N) after Blatt 1, Eq. (30), in 1e-6 mm/N.
const HEAD: f64 = 0.2588;
/// Largest deviation of the plate resilience from WALL.
const PLATES_SHARE: f64 = 0.03;
/// Range of the deviation of bolt and plates from THREAD.
const SUM_SHARE: [f64; 2] = [-0.05, 0.01];

#[test]
fn bolt_and_plates_meet_the_cut_thread() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    let project = Project::load(&folder.join("tapped-plates.bjc")).expect("case file");
    let analysis = analyse(&project.joint, &Options::default())
        .unwrap_or_else(|finding| panic!("{finding:?}"));
    let kind = &analysis.types[0];
    let plates = kind.parts_model * 1e6 / WALL - 1.0;
    let below = (kind.bolt_model + kind.parts_model) * 1e6 - HEAD;
    let sum = below / THREAD - 1.0;
    println!(
        "delta_P {:.4e} mm/N ({:+.1} %), bolt and plates below the head {below:.4}e-6 mm/N ({:+.1} %)",
        kind.parts_model,
        100.0 * plates,
        100.0 * sum
    );
    assert!(plates.abs() < PLATES_SHARE, "{plates:+.3}");
    assert!(sum > SUM_SHARE[0] && sum < SUM_SHARE[1], "{sum:+.3}");
}
