// MCalc - crates/mcalc-core/tests/rigid.rs
// Tests of the rigid body load distribution against statics and closed solutions.
// Points of a bolt array are given as x and z, vectors as x, y, z.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::rigid::distribute;
use mcalc_core::calc::{CalcError, CalcKind};
use mcalc_core::fastener::Fastener;
use mcalc_core::model::{Joint, Load, Pattern};

fn bolts(points: &[[f64; 2]]) -> Vec<Pattern> {
    let single = |(index, point): (usize, &[f64; 2])| {
        Pattern::single(&format!("S{}", index + 1), point[0], point[1])
    };
    points.iter().enumerate().map(single).collect()
}

fn joint(points: &[[f64; 2]], point: [f64; 3], force: [f64; 3], moment: [f64; 3]) -> Joint {
    Joint {
        bodies: Vec::new(),
        fasteners: vec![Fastener::example()],
        patterns: bolts(points),
        assembly: Default::default(),
        fem: Default::default(),
        loads: vec![Load {
            name: "L1".to_string(),
            point,
            force,
            moment,
            plate_pressure: false,
        }],
    }
}

fn circle(count: usize, radius: f64) -> Vec<[f64; 2]> {
    (0..count)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / count as f64;
            [radius * angle.cos(), radius * angle.sin()]
        })
        .collect()
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn assert_close(actual: f64, expected: f64) {
    let tolerance = 1e-6 * (1.0 + expected.abs());
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

/// The bolt forces have to balance force and moment of the load about the origin.
#[test]
fn bolt_forces_balance_the_load() {
    let points = [
        [-30.0, 10.0],
        [55.0, -20.0],
        [80.0, 70.0],
        [5.0, 95.0],
        [-60.0, 40.0],
    ];
    let point = [140.0, 50.0, -35.0];
    let force = [1200.0, 5000.0, -800.0];
    let moment = [40_000.0, 90_000.0, -25_000.0];
    let tested = joint(&points, point, force, moment);
    let (_, loads) = distribute(&tested).unwrap();

    let mut sum_force = [0.0; 3];
    let mut sum_moment = [0.0; 3];
    for (position, load) in points.iter().zip(&loads) {
        let bolt_force = [load.shear[0], load.axial, load.shear[1]];
        let bolt_moment = cross([position[0], 0.0, position[1]], bolt_force);
        for axis in 0..3 {
            sum_force[axis] += bolt_force[axis];
            sum_moment[axis] += bolt_moment[axis];
        }
    }
    let transfer = cross(point, force);
    for axis in 0..3 {
        assert_close(sum_force[axis], force[axis]);
        assert_close(sum_moment[axis], moment[axis] + transfer[axis]);
    }
}

/// Example of the application, checked by hand with Eq. (12) to (15) and (25).
#[test]
fn example_joint_matches_the_hand_calculation() {
    let (total, loads) = distribute(&Joint::example()).unwrap();
    assert_close(total.moment[0], -960_000.0);
    assert_close(total.moment[1], 360_000.0);
    assert_close(total.moment[2], -180_000.0);
    // Bolt S2 at x = -40, z = 75: 8000/4 + 28.125 * 40 + 42.667 * 75.
    assert_close(loads[1].axial, 6325.0);
    let twist = 360_000.0 / 28_900.0;
    assert_close(loads[1].shear[0], 750.0 + twist * 75.0);
    assert_close(loads[1].shear[1], twist * 40.0);
    // Bolt S4 at x = 40, z = -75 is relieved.
    assert_close(loads[3].axial, 2000.0 - 1125.0 - 3200.0);
}

/// Bolt circle under a bending moment: F_Amax = 4 M / (n d_t),
/// the moment share of VDI 2230 Blatt 2, Eq. (39).
#[test]
fn bolt_circle_under_bending_moment() {
    let count = 12;
    let radius = 150.0;
    let moment = 6.0e6;
    let tested = joint(
        &circle(count, radius),
        [0.0; 3],
        [0.0; 3],
        [0.0, 0.0, moment],
    );
    let (_, loads) = distribute(&tested).unwrap();
    let largest = loads.iter().map(|load| load.axial).fold(f64::MIN, f64::max);
    assert_close(largest, 4.0 * moment / (count as f64 * 2.0 * radius));
    // Bolt 1 lies on the positive x axis and takes the largest tension from M_z.
    assert_close(loads[0].axial, largest);
}

/// Bolt circle under torsion: every bolt carries M_Y / (r_S n_S), Eq. (36).
#[test]
fn bolt_circle_under_torsion() {
    let count = 8;
    let radius = 100.0;
    let torsion = 2.0e6;
    let tested = joint(
        &circle(count, radius),
        [0.0; 3],
        [0.0; 3],
        [0.0, torsion, 0.0],
    );
    let (_, loads) = distribute(&tested).unwrap();
    for load in &loads {
        assert_close(load.shear_magnitude(), torsion / (count as f64 * radius));
        assert_close(load.axial, 0.0);
    }
    // Bolt 1 lies on the positive x axis: a positive M_Y pushes it towards -z.
    assert_close(loads[0].shear[1], -torsion / (count as f64 * radius));
}

/// Bolts on one line carry a moment about the normal of the line only.
#[test]
fn bolt_row_rejects_moment_about_its_own_axis() {
    let row = [[-50.0, 0.0], [0.0, 0.0], [50.0, 0.0]];
    let about_z = joint(&row, [0.0; 3], [0.0; 3], [0.0, 0.0, 10_000.0]);
    let (_, loads) = distribute(&about_z).unwrap();
    assert_close(loads[2].axial, 100.0);
    assert_close(loads[1].axial, 0.0);

    let about_x = joint(&row, [0.0; 3], [0.0; 3], [10_000.0, 0.0, 0.0]);
    assert_eq!(distribute(&about_x), Err(CalcError::TiltNotCarried));
}

/// A single bolt has no lever arm against the moment about y; it carries
/// the moment as torque M_Y in its interface, (R2/1).
#[test]
fn single_bolt_carries_torsion_in_its_interface() {
    let single = [[10.0, 10.0]];
    let centric = joint(&single, [10.0, 0.0, 10.0], [0.0, 500.0, 0.0], [0.0; 3]);
    let (_, loads) = distribute(&centric).unwrap();
    assert_close(loads[0].axial, 500.0);
    assert_close(loads[0].torque, 0.0);

    let twisted = joint(&single, [10.0, 0.0, 10.0], [0.0; 3], [0.0, 1000.0, 0.0]);
    let (_, loads) = distribute(&twisted).unwrap();
    assert_close(loads[0].torque, 1000.0);
    assert_close(loads[0].shear_magnitude(), 0.0);
}

#[test]
fn joint_without_bolts_has_no_result() {
    let empty = Joint::default();
    assert_eq!(CalcKind::RigidBody.run(&empty), Err(CalcError::NoBolts));
}

#[test]
fn example_joint_yields_three_tables() {
    let tables = CalcKind::RigidBody.run(&Joint::example()).unwrap();
    assert_eq!(tables.len(), 3);
    assert_eq!(tables[0].rows.len(), 4);
}
