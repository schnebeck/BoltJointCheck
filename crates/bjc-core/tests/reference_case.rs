// BoltJointCheck - crates/bjc-core/tests/reference_case.rs
// The comparison case lies inside Blatt 1 and keeps the bolt places.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use bjc_core::coverage::covered;
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_core::reference_case::reference_case;

fn sample(name: &str) -> Joint {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    Project::load(&root.join(name)).expect("sample").joint
}

fn check(joint: &Joint) {
    let case = reference_case(joint).expect("comparison case");
    assert!(covered(&case.joint));
    let places = |joint: &Joint| -> Vec<[f64; 2]> {
        joint.bolts().iter().map(|bolt| [bolt.x, bolt.z]).collect()
    };
    assert_eq!(places(joint), places(&case.joint));
    let total = case.pull * joint.bolts().len() as f64;
    assert!((case.joint.loads[0].force[1] - total).abs() < 1e-9 * total);
}

#[test]
fn heads_and_grooves_beyond_the_guideline_give_way() {
    check(&sample("countersunk-cover.bjc"));
    check(&sample("flange-groove.bjc"));
}

#[test]
fn mixed_diameters_become_the_smallest_type() {
    let mut joint = sample("bolt-pattern.bjc");
    let copy = joint.copy_fastener(0).expect("copy");
    joint.fasteners[copy].diameter = 10.0;
    joint.fasteners[copy].pitch = 1.5;
    assert!(joint.fasteners[copy].apply_standard_sizes());
    joint.patterns[0].fastener = copy;
    assert!(!covered(&joint));
    check(&joint);
    let case = reference_case(&joint).expect("comparison case");
    assert_eq!(case.joint.used_fasteners(), vec![copy]);
}

#[test]
fn a_single_bolt_has_no_comparison_case() {
    assert_eq!(reference_case(&sample("vdi-2230-1-b1.bjc")), None);
}
