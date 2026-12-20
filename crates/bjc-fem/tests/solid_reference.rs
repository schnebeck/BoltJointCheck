// BoltJointCheck - crates/bjc-fem/tests/solid_reference.rs
// The solid bolt against the solid models of check_solid.py.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The cases `solid-plates` and `solid-washers` of tools/fem_reference:
//! the plates of 15 and 20 mm of `check_plates.py` under one M12 through
//! bolt with shank 25 mm, the second case with washers of 2.5 mm under
//! head and nut. The plates are held and loaded at their outer rims.
//! `check_solid.py` models bolt, washers and plates as bodies of
//! revolution in CalculiX and gives the resilience of the whole joint and
//! that of the plates between the bearing rings; the bolt is their
//! difference. The coarse and the fine mesh of the model each meet them
//! within the shares below.

use std::path::PathBuf;

use bjc_core::fem::MeshLevel;
use bjc_core::project::Project;
use bjc_fem::{analyse, BoltMode, Options};

/// Resilience of the joint and of the bolt in the reference, 1e-6 mm/N.
struct Reference {
    case: &'static str,
    total: f64,
    bolt: f64,
}

const CASES: [Reference; 2] = [
    Reference {
        case: "solid-plates",
        total: 2.984,
        bolt: 2.399,
    },
    Reference {
        case: "solid-washers",
        total: 3.511,
        bolt: 2.734,
    },
];

/// Largest deviation of the joint resilience from the reference.
const TOTAL_SHARE: f64 = 0.025;
/// Largest deviation of the bolt resilience from the reference.
const BOLT_SHARE: f64 = 0.015;

fn check(level: MeshLevel) {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/fem_reference/cases");
    // The reference merges the thread into nut and plate as the model does
    // without the resilience of the thread turns.
    let options = Options {
        mode: BoltMode::Solid,
        bare_thread: true,
        ..Options::default()
    };
    for reference in CASES {
        let file = folder.join(format!("{}.bjc", reference.case));
        let mut joint = Project::load(&file).expect("case file").joint;
        joint.fem.mesh = level;
        let analysis = analyse(&joint, &options).unwrap_or_else(|finding| panic!("{finding:?}"));
        let kind = &analysis.types[0];
        let bolt = kind.bolt_model * 1e6 / reference.bolt - 1.0;
        let total = (kind.bolt_model + kind.parts_model) * 1e6 / reference.total - 1.0;
        println!(
            "{} {level:?}: bolt {:.4e} ({:+.1} %), joint {:.4e} mm/N ({:+.1} %)",
            reference.case,
            kind.bolt_model,
            100.0 * bolt,
            kind.bolt_model + kind.parts_model,
            100.0 * total
        );
        assert!(
            bolt.abs() < BOLT_SHARE,
            "{} bolt {bolt:+.3}",
            reference.case
        );
        assert!(
            total.abs() < TOTAL_SHARE,
            "{} joint {total:+.3}",
            reference.case
        );
    }
}

#[test]
fn coarse_solid_bolt_meets_the_reference() {
    check(MeshLevel::Coarse);
}

#[test]
fn fine_solid_bolt_meets_the_reference() {
    check(MeshLevel::Fine);
}
