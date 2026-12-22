// BoltJointCheck - crates/bjc-app/tests/fem_doubts.rs
// Weak points of a model run reach the verdict.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use bjc_app::fem_doubts::doubts;
use bjc_app::samples::{self, Sample};
use bjc_app::session::Session;
use bjc_core::calc::single::point::point;
use bjc_core::model::Joint;
use bjc_fem::result::{Analysis, PreloadSource, Sliding, TypeResult};
use bjc_fem::Stop;

fn joint(sample: &Sample) -> Joint {
    let mut session = Session::default();
    session.show_sample(sample).expect("sample");
    session.joint.clone()
}

fn analysis(joint: &Joint, share: f64) -> Analysis {
    let mut found = fem_common::quick(joint, &Stop::default()).expect("result");
    let least = point(joint, 0).expect("point").service;
    found.types = vec![TypeResult {
        fastener: 0,
        preload: share * least,
        source: PreloadSource::Given,
        bolt_model: 1.0e-6,
        bolt_guideline: 1.0e-6,
        parts_model: 1.0e-6,
        parts_guideline: 1.0e-6,
    }];
    found.sizes.pairs = 1000;
    found
}

#[test]
fn a_sound_run_leaves_no_doubt() {
    for sample in [&samples::COUNTERSUNK, &samples::ROW] {
        let joint = joint(sample);
        assert!(doubts(&joint, &analysis(&joint, 1.0)).is_empty());
        assert!(doubts(&joint, &analysis(&joint, 0.5)).is_empty());
    }
}

#[test]
fn an_unsettled_interface_weakens_every_joint() {
    let joint = joint(&samples::ROW);
    let mut found = analysis(&joint, 1.0);
    found.sliding = Sliding::Unsettled;
    assert_eq!(doubts(&joint, &found).len(), 1);
    found.sizes.undecided = [0, 0, 11];
    assert_eq!(doubts(&joint, &found).len(), 2);
    found.sizes.undecided = [0, 0, 10];
    assert_eq!(doubts(&joint, &found).len(), 1);
}

/// Where the model calculation covers the joint, it stands beside the model
/// with F_Vmin and the bending of the cover.
#[test]
fn preload_and_pressure_count_without_the_model_calculation() {
    for (sample, expected) in [(&samples::COUNTERSUNK, 2), (&samples::ROW, 0)] {
        let mut joint = joint(sample);
        joint.loads[0].plate_pressure = true;
        let found = doubts(&joint, &analysis(&joint, 1.2));
        assert_eq!(found.len(), expected, "{found:?}");
        assert!(found.iter().all(|text| !text.contains('{')));
    }
}
