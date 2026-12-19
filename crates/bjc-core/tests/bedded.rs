// BoltJointCheck - crates/bjc-core/tests/bedded.rs
// Tests of the bolt row as elastically bedded beam.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use bjc_core::calc::bedded::{distribute, Stiffness};
use bjc_core::calc::{CalcError, CalcKind};
use bjc_core::model::{Joint, Layout, Pattern, ShapeKind};

fn assert_within(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

/// Third derivative of the shear force by central differences.
fn third_derivative(shear: impl Fn(f64) -> f64, x: f64, step: f64) -> f64 {
    let outer = shear(x + 2.0 * step) - shear(x - 2.0 * step);
    let inner = shear(x + step) - shear(x - step);
    (outer - 2.0 * inner) / (2.0 * step.powi(3))
}

/// The example row with the load moved by `beyond` past the end of the beam.
fn pulled_beyond(beyond: f64) -> Joint {
    let mut joint = Joint::example_row();
    joint.loads[0].point[2] += beyond;
    joint
}

#[test]
fn example_row_is_read_from_the_bolt_table() {
    let beam = distribute(&Joint::example_row()).unwrap();
    assert_eq!(beam.row.order, vec![0, 1, 2, 3]);
    assert_within(beam.row.pitch, 25.0, 1e-9);
    assert_within(beam.row.length(), 100.0, 1e-9);
    assert_within(beam.width, 40.0, 1e-12);
    assert_within(beam.height, 50.0, 1e-12);
    // l_0^4 = h^3 * h_F / 3 for the rectangle, from Eq. (49) and (52).
    let expected = (50.0_f64.powi(3) * 40.0 / 3.0).powf(0.25);
    assert_within(beam.elastic_length, expected, 1e-9);
    assert_eq!(beam.stiffness(), Stiffness::Bending);
    // Tapped thread joint: w * l_K / 4 = 25 mm to w * l_K / 2 = 50 mm.
    assert_eq!(beam.bedding_range, [25.0, 50.0]);
    assert_within(beam.end_force, 6000.0, 1e-9);
    assert_within(beam.end_moment, 0.0, 1e-6);
}

/// Eq. (48) with Q = dM/dx gives M = -(l_0^4 / 4) * d^3 Q / dx^3. The moment
/// has to vanish at the free end and to equal M_B at the loaded end.
#[test]
fn shear_force_meets_the_boundary_conditions() {
    for beyond in [0.0, 30.0] {
        let beam = distribute(&pulled_beyond(beyond)).unwrap();
        let length = beam.row.length();
        let shear = |x: f64| beam.shear(x);
        assert_within(shear(0.0), 0.0, 1e-9);
        assert_within(shear(length), beam.end_force, 1e-6);
        let quarter = beam.elastic_length.powi(4) / 4.0;
        let moment = |x: f64| -quarter * third_derivative(shear, x, length / 400.0);
        assert_within(beam.end_moment, -6000.0 * beyond, 1e-6);
        // The differences are exact to a small share of the moments F * l_0.
        let tolerance = 1e-4 * 6000.0 * beam.elastic_length;
        assert_within(moment(0.0), 0.0, tolerance);
        assert_within(moment(length), beam.end_moment, tolerance);
    }
}

#[test]
fn bolt_loads_add_up_to_the_end_force() {
    for beyond in [0.0, 12.5, 80.0] {
        let beam = distribute(&pulled_beyond(beyond)).unwrap();
        assert_within(beam.loads.iter().sum::<f64>(), 6000.0, 1e-6);
        assert_within(beam.rigid_loads.iter().sum::<f64>(), 6000.0, 1e-6);
    }
}

#[test]
fn bedded_beam_loads_the_last_bolt_more_than_a_rigid_beam() {
    let beam = distribute(&Joint::example_row()).unwrap();
    assert!(beam.loads[3] > beam.rigid_loads[3]);
    assert!(beam.loads[3] > beam.loads[2]);
    assert!(beam.loads[0] < 0.0);
}

/// A rigid beam rests on a bedding with a straight pressure line: the shear
/// force of an end force F is Q = F (3 x^2 / l^2 - 2 x / l).
#[test]
fn stiff_beam_approaches_the_rigid_limit() {
    let mut joint = Joint::example_row();
    joint.bodies[1].thickness = 2000.0;
    joint.assembly.bedding_height = 2000.0;
    let beam = distribute(&joint).unwrap();
    assert_eq!(beam.stiffness(), Stiffness::Rigid);
    let rigid = |x: f64| 6000.0 * (3.0 * x * x / 1e4 - 2.0 * x / 100.0);
    for step in 0..4 {
        let expected = rigid(25.0 * (step + 1) as f64) - rigid(25.0 * step as f64);
        assert_within(beam.loads[step], expected, 0.5);
    }
}

#[test]
fn row_is_counted_from_the_end_away_from_the_load() {
    let mut joint = Joint::example_row();
    joint.loads[0].point[2] = -50.0;
    let mirrored = distribute(&joint).unwrap();
    let plain = distribute(&Joint::example_row()).unwrap();
    assert_eq!(mirrored.row.order, vec![3, 2, 1, 0]);
    for step in 0..4 {
        assert_within(mirrored.loads[step], plain.loads[step], 1e-6);
    }
}

#[test]
fn thin_beam_bends_in_waves() {
    let mut joint = Joint::example_row();
    joint.bodies[1].thickness = 10.0;
    let beam = distribute(&joint).unwrap();
    assert!(beam.lambda > PI);
    assert_eq!(beam.stiffness(), Stiffness::Wavy);
}

#[test]
fn unsuitable_joints_are_named() {
    assert_eq!(
        distribute(&Joint::example()).unwrap_err(),
        CalcError::NotARow
    );
    let mut joint = Joint::example_row();
    joint.patterns[0].layout = Layout::Line {
        count: 3,
        spacing: 25.0,
        angle: 80.0,
    };
    joint.patterns.push(Pattern::single("S9", 0.0, 60.0));
    assert_eq!(distribute(&joint).unwrap_err(), CalcError::NotARow);
    let mut joint = Joint::example_row();
    joint.loads[0].point[2] = 10.0;
    assert_eq!(distribute(&joint).unwrap_err(), CalcError::LoadInsideRow);
    let mut joint = Joint::example_row();
    joint.loads[0].point[0] = 5.0;
    assert_eq!(distribute(&joint).unwrap_err(), CalcError::LoadBesideRow);
    let mut joint = Joint::example_row();
    joint.bodies[1].shape = ShapeKind::Disc;
    assert_eq!(distribute(&joint).unwrap_err(), CalcError::BeamSection);
    let mut joint = Joint::example_row();
    joint.assembly.bedding_height = 0.0;
    assert_eq!(distribute(&joint).unwrap_err(), CalcError::BeddingRange);
}

#[test]
fn example_row_runs_every_calculation() {
    for kind in CalcKind::ALL {
        let tables = kind.run(&Joint::example_row());
        assert!(tables.is_ok(), "{kind:?}: {tables:?}");
    }
    let tables = CalcKind::BeddedBeam.run(&Joint::example_row()).unwrap();
    assert_eq!(tables.len(), 2);
    assert_eq!(tables[1].rows.len(), 4);
}
