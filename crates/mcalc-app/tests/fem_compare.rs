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

/// Columns and rows of the comparison: every bolt has the rows FE, rigid
/// and deviation.
const AXIAL: usize = 2;
const SHEAR: usize = 3;
const ROWS_PER_BOLT: usize = 3;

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
    let rows = table.rows.chunks(ROWS_PER_BOLT);
    assert_eq!(rows.len(), analysis.bolts.len());
    for (rows, bolt) in rows.zip(&analysis.bolts) {
        let [fem, _, delta] = rows else {
            panic!("three rows per bolt: {rows:?}");
        };
        assert_eq!(fem[0], Cell::text(&bolt.name));
        let axial = number(&fem[AXIAL]);
        assert!((axial - bolt.added - bolt.plate_relief).abs() < 1e-9);
        assert!(number(&delta[AXIAL]).abs() < AXIAL_LIMIT, "{delta:?}");
        assert!(number(&delta[SHEAR]).abs() < SHEAR_LIMIT, "{delta:?}");
    }
}

#[test]
fn a_joint_outside_rigid_body_mechanics_has_no_comparison() {
    let joint = sample_joint(&samples::COUNTERSUNK);
    assert!(fem_compare::table(&joint, &made_up(&joint)).is_none());
    let joint = sample_joint(&samples::PATTERN);
    assert!(fem_compare::table(&joint, &made_up(&joint)).is_some());
}
