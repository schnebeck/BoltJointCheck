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

/// Largest deviations at the most loaded bolt on the coarse mesh of the
/// sample, in percent of the rigid value.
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
    let mut most_loaded = (0.0, None);
    for (rows, bolt) in rows.zip(&analysis.bolts) {
        let [fem, rigid, delta] = rows else {
            panic!("three rows per bolt: {rows:?}");
        };
        assert_eq!(fem[0], Cell::text(&bolt.name));
        let axial = number(&fem[AXIAL]);
        assert!((axial - bolt.added - bolt.plate_relief).abs() < 1e-9);
        let reference = number(&rigid[AXIAL]);
        let expected = fem_compare::deviation((axial, reference));
        assert_eq!(delta[AXIAL], expected);
        if reference.abs() > most_loaded.0 {
            most_loaded = (reference.abs(), Some(delta));
        }
    }
    let delta = most_loaded.1.expect("a loaded bolt");
    assert!(number(&delta[AXIAL]).abs() < AXIAL_LIMIT, "{delta:?}");
    assert!(number(&delta[SHEAR]).abs() < SHEAR_LIMIT, "{delta:?}");
}

#[test]
fn the_deviation_is_taken_against_the_rigid_value() {
    let percent = |pair| number(&fem_compare::deviation(pair));
    assert!((percent((110.0, 100.0)) - 10.0).abs() < 1e-9);
    assert!((percent((-600.0, -75.0)) + 700.0).abs() < 1e-9);
    assert_eq!(fem_compare::deviation((5.0, 0.0)), Cell::text(""));
}

#[test]
fn a_joint_outside_rigid_body_mechanics_has_no_comparison() {
    let joint = sample_joint(&samples::COUNTERSUNK);
    assert!(fem_compare::table(&joint, &made_up(&joint)).is_none());
    let joint = sample_joint(&samples::PATTERN);
    assert!(fem_compare::table(&joint, &made_up(&joint)).is_some());
}

/// Column of the torque about the bolt axis in N m.
const TORQUE: usize = 5;

/// The flywheel of example B3 turns its single bolt about the bolt axis:
/// rigid body mechanics gives the bolt no axial or transverse force but
/// the whole torque, which the interface passes on by friction in the
/// model as well. The shank takes a small part in torsion.
#[test]
fn the_torque_about_the_bolt_axis_is_compared() {
    let joint = sample_joint(&samples::FLYWHEEL);
    let analysis = analyse(&joint, &Options::default()).expect("an analysis");
    let table = fem_compare::table(&joint, &analysis).expect("a comparison");
    let [fem, rigid, delta] = &table.rows[..] else {
        panic!("one bolt: {:?}", table.rows);
    };
    println!("FE {fem:?}\nrigid {rigid:?}\ndelta {delta:?}");
    assert_eq!(number(&rigid[AXIAL]), 0.0);
    let torque = number(&rigid[TORQUE]);
    assert!(torque > 0.0, "{torque}");
    assert!(number(&delta[TORQUE]).abs() < SHEAR_LIMIT, "{delta:?}");
}

/// On the flange the bolts on the neutral axis of the bending moment get
/// no axial force from rigid body mechanics but a remainder of rounding;
/// their deviation stays empty instead of an enormous percentage.
#[test]
fn a_rigid_value_of_rounding_size_counts_as_zero() {
    let joint = sample_joint(&samples::FLANGE);
    let table = fem_compare::table(&joint, &made_up(&joint)).expect("a comparison");
    let mut empty = 0;
    for rows in table.rows.chunks(ROWS_PER_BOLT) {
        let [_, rigid, delta] = rows else {
            panic!("three rows per bolt: {rows:?}");
        };
        if number(&rigid[AXIAL]) == 0.0 {
            assert_eq!(delta[AXIAL], Cell::text(""));
            empty += 1;
        }
    }
    assert_eq!(empty, 2);
}
