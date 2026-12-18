// MCalc - crates/mcalc-app/tests/fem_compare.rs
// The comparison of the FE bolt forces with rigid body mechanics.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use std::sync::OnceLock;

use mcalc_app::samples;
use mcalc_app::{fem_compare, fem_introduction, fem_shares};
use mcalc_core::model::Joint;
use mcalc_core::table::Cell;
use mcalc_fem::result::Analysis;
use mcalc_fem::{analyse, Options, Stop};

/// Columns and rows of the comparison: every bolt has the rows FE, rigid
/// and deviation.
const AXIAL: usize = 2;
const SHEAR: usize = 3;
const ROWS_PER_BOLT: usize = 3;
/// The deviation of a value that is a small difference of large shares.
const DASH: Cell = Cell::Label("compare.spread");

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

/// The FE result of the bolt pattern, computed once for all tests.
fn pattern() -> &'static (Joint, Analysis) {
    static FOUND: OnceLock<(Joint, Analysis)> = OnceLock::new();
    FOUND.get_or_init(|| {
        let joint = sample_joint(&samples::PATTERN);
        let analysis = analyse(&joint, &Options::default()).expect("an analysis");
        (joint, analysis)
    })
}

#[test]
fn both_methods_agree_in_axial_and_transverse_force_on_the_bolt_pattern() {
    let (joint, analysis) = pattern();
    let table = fem_compare::table(joint, analysis).expect("a comparison");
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
        if delta[AXIAL] != DASH {
            let expected = (axial - reference) / reference.abs() * 100.0;
            assert!((number(&delta[AXIAL]) - expected).abs() < 1e-9);
        }
        if reference.abs() > most_loaded.0 {
            most_loaded = (reference.abs(), Some(delta));
        }
    }
    let delta = most_loaded.1.expect("a loaded bolt");
    assert!(number(&delta[AXIAL]).abs() < AXIAL_LIMIT, "{delta:?}");
    assert!(number(&delta[SHEAR]).abs() < SHEAR_LIMIT, "{delta:?}");
}

/// At S1 of the bolt pattern the shares 2000 N, -3200 N and 1125 N leave
/// -75 N: a percentage of that would be some hundreds. The deviation gets a
/// dash; the bolts with large forces keep their percentage.
#[test]
fn a_small_difference_of_large_shares_gets_no_percentage() {
    let (joint, analysis) = pattern();
    let table = fem_compare::table(joint, analysis).expect("a comparison");
    let dashed: Vec<&Cell> = table
        .rows
        .chunks(ROWS_PER_BOLT)
        .filter(|rows| rows[2][AXIAL] == DASH)
        .map(|rows| &rows[0][0])
        .collect();
    assert_eq!(dashed, [&Cell::text("S1")]);
}

/// The shares of the axial force on the bolt pattern: the even share
/// agrees, the tilting shares of the model are some 14 % larger, and a
/// rest of about a hundred newtons is left that a rigid plate cannot have.
#[test]
fn the_shares_of_the_axial_force_compare_large_with_large() {
    let (joint, analysis) = pattern();
    let table = fem_shares::table(joint, analysis).expect("the shares");
    println!("{:?}", table.rows);
    let [even, along_x, along_z, rest] = &table.rows[..] else {
        panic!("four shares: {:?}", table.rows);
    };
    assert!(
        (number(&even[1]) - number(&even[2])).abs() < 1.0,
        "{even:?}"
    );
    assert!((number(&along_x[2]) + 1125.0).abs() < 1e-6, "{along_x:?}");
    assert!((number(&along_z[2]) - 3200.0).abs() < 1e-6, "{along_z:?}");
    for share in [along_x, along_z] {
        let delta = number(&share[3]);
        assert!((5.0..25.0).contains(&delta), "{share:?}");
    }
    assert!(number(&rest[2]).abs() < 1e-6, "{rest:?}");
    assert!((20.0..300.0).contains(&number(&rest[1])), "{rest:?}");
}

/// Linear values are fitted exactly; across a bolt row there is no slope,
/// and a value that cancels its shares has a spread far above itself.
#[test]
fn the_fit_splits_linear_values_into_their_shares() {
    let offsets = [[-40.0, -75.0], [-40.0, 75.0], [40.0, 75.0], [40.0, -75.0]];
    let values: Vec<f64> = offsets
        .iter()
        .map(|o| 2000.0 - 1125.0 / 40.0 * o[0] + 3200.0 / 75.0 * o[1])
        .collect();
    let fit = fem_shares::fit(&offsets, &values);
    assert!((fit.even - 2000.0).abs() < 1e-9);
    assert!((fit.slope[0] * 40.0 + 1125.0).abs() < 1e-9);
    assert!((fit.slope[1] * 75.0 - 3200.0).abs() < 1e-9);
    let spreads = fem_shares::spreads(&offsets, std::slice::from_ref(&values));
    assert!((values[0] + 75.0).abs() < 1e-9);
    assert!((spreads[0] - 4075.0).abs() < 1e-9, "{spreads:?}");
    let row = [[0.0, -50.0], [0.0, 0.0], [0.0, 50.0]];
    let fit = fem_shares::fit(&row, &[1.0, 2.0, 3.0]);
    assert!(fit.slope[0].abs() < 1e-12);
    assert!((fit.slope[1] - 0.02).abs() < 1e-12);
}

#[test]
fn the_deviation_is_taken_against_the_rigid_value() {
    let percent = |pair| number(&fem_compare::deviation(pair, 0.0));
    assert!((percent((110.0, 100.0)) - 10.0).abs() < 1e-9);
    assert!((percent((-600.0, -75.0)) + 700.0).abs() < 1e-9);
    assert_eq!(fem_compare::deviation((5.0, 0.0), 0.0), Cell::text(""));
    assert_eq!(fem_compare::deviation((-478.0, -75.0), 4075.0), DASH);
    assert!(matches!(
        fem_compare::deviation((-478.0, -75.0), 225.0),
        Cell::Number(_)
    ));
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

/// The bolt pattern takes its load through the whole upper face and
/// holds the whole lower face: most of the load passes the bolts through
/// the plates, and the model gives a small n where the verification takes
/// n = 1 of the rigid body model. A note names both.
#[test]
fn the_model_shows_its_load_introduction_factor() {
    let (joint, analysis) = pattern();
    let [model, check] = fem_introduction::factors(joint, analysis, 0).expect("factors");
    let model = model.expect("a pulled bolt");
    assert!((0.01..0.15).contains(&model), "{model}");
    assert_eq!(check, Some(1.0));
    let notes = fem_introduction::notes(joint, analysis);
    assert_eq!(notes.len(), 1, "{notes:?}");
}

/// Example B4 takes n from Table 2 for a load that enters as the model
/// lets it enter: both factors agree.
#[test]
fn both_factors_agree_where_the_load_enters_alike() {
    let joint = sample_joint(&samples::CONNECTING_ROD);
    let analysis = analyse(&joint, &Options::default()).expect("an analysis");
    let [model, check] = fem_introduction::factors(&joint, &analysis, 0).expect("factors");
    let (model, check) = (model.expect("a pulled bolt"), check.expect("a factor"));
    assert!((model / check - 1.0).abs() < 0.15, "{model} {check}");
    assert!(fem_introduction::notes(&joint, &analysis).is_empty());
}
