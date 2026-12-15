// MCalc - crates/mcalc-app/tests/fem_compare.rs
// The comparison of the FE bolt forces with rigid body mechanics.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use mcalc_app::fem_compare;
use mcalc_app::samples;
use mcalc_core::model::Joint;
use mcalc_core::table::Cell;
use mcalc_fem::result::Analysis;
use mcalc_fem::{analyse, Options, Stop};

/// Columns of the comparison.
const AXIAL_FEM: usize = 1;
const AXIAL_DELTA: usize = 3;
const SHEAR_DELTA: usize = 6;

/// Largest deviations on the coarse mesh of the sample, in percent of the
/// largest magnitude.
const AXIAL_LIMIT: f64 = 15.0;
const SHEAR_LIMIT: f64 = 20.0;

fn sample_joint(sample: &samples::Sample) -> Joint {
    sample.project().expect("sample").joint
}

fn number(cell: &Cell) -> f64 {
    match cell {
        Cell::Number(value) => *value,
        other => panic!("no number: {other:?}"),
    }
}

/// A made-up result with one bolt result for every bolt of the joint.
fn made_up(joint: &Joint) -> Analysis {
    let mut analysis = fem_common::quick(joint, &Stop::default()).expect("result");
    let bolt = analysis.bolts[0].clone();
    analysis.bolts = vec![bolt; joint.bolts().len()];
    analysis
}

#[test]
fn both_methods_agree_in_axial_and_transverse_force_on_the_bolt_pattern() {
    let joint = sample_joint(&samples::PATTERN);
    let analysis = analyse(&joint, &Options::default()).expect("an analysis");
    let table = fem_compare::table(&joint, &analysis).expect("a comparison");
    assert_eq!(table.rows.len(), analysis.bolts.len());
    for (row, bolt) in table.rows.iter().zip(&analysis.bolts) {
        let axial = number(&row[AXIAL_FEM]);
        assert!((axial - bolt.added - bolt.plate_relief).abs() < 1e-9);
        let axial_delta = number(&row[AXIAL_DELTA]);
        assert!(axial_delta.abs() < AXIAL_LIMIT, "{row:?}");
        let shear_delta = number(&row[SHEAR_DELTA]);
        assert!(shear_delta.abs() < SHEAR_LIMIT, "{row:?}");
    }
}

#[test]
fn a_joint_outside_rigid_body_mechanics_has_no_comparison() {
    let joint = sample_joint(&samples::COUNTERSUNK);
    assert!(fem_compare::table(&joint, &made_up(&joint)).is_none());
    let joint = sample_joint(&samples::PATTERN);
    assert!(fem_compare::table(&joint, &made_up(&joint)).is_some());
}
