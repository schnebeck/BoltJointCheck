// BoltJointCheck - crates/bjc-core/tests/bedded_fit.rs
// Tests of the check whether the bolts form a row for the bedded beam.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::bedded_fit::{row_fit, RowFit};
use bjc_core::calc::{CalcError, CalcKind};
use bjc_core::model::{Joint, Layout, Pattern};

/// The example row with its bolts in the given layout.
fn laid_out(layout: Layout) -> Joint {
    let mut joint = Joint::example_row();
    joint.patterns[0].layout = layout;
    joint
}

#[test]
fn a_row_of_equal_pitch_fits() {
    let joint = Joint::example_row();
    assert_eq!(row_fit(&joint), RowFit::Row);
    assert!(CalcKind::BeddedBeam.run(&joint).is_ok());
}

#[test]
fn single_bolts_on_a_line_at_equal_spacing_fit() {
    let mut joint = Joint::example_row();
    let bolts = joint.bolts();
    joint.patterns = bolts
        .iter()
        .rev()
        .map(|bolt| Pattern::single(&bolt.name, bolt.x, bolt.z))
        .collect();
    assert_eq!(row_fit(&joint), RowFit::Row);
}

#[test]
fn a_bolt_circle_does_not_fit() {
    let joint = laid_out(Layout::Circle {
        count: 6,
        diameter: 80.0,
        angle: 0.0,
    });
    assert_eq!(row_fit(&joint), RowFit::Circle);
    assert_eq!(
        CalcKind::BeddedBeam.run(&joint).unwrap_err(),
        CalcError::NotARow
    );
}

#[test]
fn a_grid_of_several_rows_does_not_fit() {
    let joint = laid_out(Layout::Grid {
        count_x: 2,
        count_z: 3,
        spacing_x: 30.0,
        spacing_z: 30.0,
    });
    assert_eq!(row_fit(&joint), RowFit::Grid);
}

#[test]
fn a_grid_of_one_row_fits() {
    let joint = laid_out(Layout::Grid {
        count_x: 1,
        count_z: 4,
        spacing_x: 30.0,
        spacing_z: 25.0,
    });
    assert_eq!(row_fit(&joint), RowFit::Row);
}

#[test]
fn unequal_spacing_and_scattered_bolts_are_told_apart() {
    let mut joint = Joint::example_row();
    let last = joint.bolts().last().map(|bolt| [bolt.x, bolt.z]).unwrap();
    joint
        .patterns
        .push(Pattern::single("S9", last[0], last[1] + 60.0));
    assert_eq!(row_fit(&joint), RowFit::UnequalPitch);
    let mut joint = Joint::example();
    assert_eq!(row_fit(&joint), RowFit::OffLine);
    joint.patterns.truncate(1);
    assert_eq!(row_fit(&joint), RowFit::OneBolt);
    joint.patterns.clear();
    assert_eq!(row_fit(&joint), RowFit::NoBolts);
}
