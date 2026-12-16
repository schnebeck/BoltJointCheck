// MCalc - crates/mcalc-core/tests/plate_pressure.rs
// Internal pressure on a circular plate clamped on the bolt circle, VDI 2230 Blatt 2, 6.3.2.4.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::rigid::distribute;
use mcalc_core::eccentric::Eccentric;
use mcalc_core::model::{Joint, Layout, Pattern};
use mcalc_core::validate::{validate, IssueKind};

/// p A_I of 2 N/mm^2 on a plate of 100 mm diameter.
const PRESSURE_FORCE: f64 = 2.0 * std::f64::consts::PI / 4.0 * 100.0 * 100.0;
const COUNT: usize = 8;

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9 * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

/// Eight bolts on a circle of 150 mm under the pressure force alone.
fn cover(plate: bool) -> Joint {
    let mut joint = Joint::example();
    joint.patterns = vec![Pattern {
        name: "S".to_string(),
        x: 0.0,
        z: 0.0,
        fastener: 0,
        layout: Layout::Circle {
            count: COUNT,
            diameter: 150.0,
            angle: 0.0,
        },
    }];
    joint.loads.truncate(1);
    let load = &mut joint.loads[0];
    load.point = [0.0; 3];
    load.force = [0.0, PRESSURE_FORCE, 0.0];
    load.moment = [0.0; 3];
    load.plate_pressure = plate;
    joint
}

/// F_Amax = F_A + F_AM = 1.25 p A_I / n_S, Eq. (44) to (46).
#[test]
fn the_plate_moment_adds_a_quarter_to_every_bolt() {
    let (_, plain) = distribute(&cover(false)).unwrap();
    let (total, plate) = distribute(&cover(true)).unwrap();
    near(total.plate_force, PRESSURE_FORCE);
    for (bolt, without) in plate.iter().zip(&plain) {
        near(without.axial, PRESSURE_FORCE / COUNT as f64);
        near(bolt.axial, 1.25 * PRESSURE_FORCE / COUNT as f64);
    }
}

/// The plate moment needs bolts on one circle, and the eccentric loading
/// of Blatt 1 must not count it again.
#[test]
fn the_input_check_names_a_plate_off_its_circle() {
    let kinds = |joint: &Joint| -> Vec<IssueKind> {
        validate(joint)
            .into_iter()
            .map(|issue| issue.kind)
            .collect()
    };
    assert!(!kinds(&cover(true)).contains(&IssueKind::PlateCircle));
    let mut square = cover(true);
    square.patterns = Joint::example_row().patterns;
    assert!(kinds(&square).contains(&IssueKind::PlateCircle));
    let mut eccentric = cover(true);
    eccentric.fasteners[0].eccentric = Some(Eccentric::default());
    assert!(kinds(&eccentric).contains(&IssueKind::PlateEccentric));
}
