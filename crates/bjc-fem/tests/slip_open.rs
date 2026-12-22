// BoltJointCheck - crates/bjc-fem/tests/slip_open.rs
// Safety against slipping where an interface has opened at a bolt.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_fem::bolt_clamp::{BoltClamp, FaceAt};
use bjc_fem::slip_safety::slip_at;

fn face(clamp: f64, preload: f64, rates: [f64; 2]) -> FaceAt {
    FaceAt {
        clamp,
        preload,
        shear: 0.0,
        torque: 0.0,
        demand: rates[0],
        capacity: rates[1],
        speed: 1.0,
        turn: 0.0,
    }
}

fn clamp(faces: Vec<FaceAt>) -> BoltClamp {
    BoltClamp {
        residual: 0.0,
        relief: 0.0,
        shear: 0.0,
        torque: 0.0,
        faces,
    }
}

#[test]
fn a_closed_interface_has_friction_over_demand() {
    let found = slip_at(&clamp(vec![face(5000.0, 6000.0, [250.0, 500.0])]), 0.0, 0.0);
    assert!((found.safety - 2.0).abs() < 1e-12);
    assert!((found.friction_clamp - 2500.0).abs() < 1e-9);
}

/// An interface without closed pairs drives no motion and has no friction
/// either; beside a closed one it still decides.
#[test]
fn an_open_interface_has_no_safety() {
    let open = face(0.0, 6000.0, [0.0, 0.0]);
    let closed = face(5000.0, 6000.0, [250.0, 500.0]);
    for faces in [vec![open], vec![open, closed], vec![closed, open]] {
        let found = slip_at(&clamp(faces), 0.0, 0.0);
        assert_eq!(found.safety, 0.0);
        assert_eq!(found.residual, 0.0);
        assert!(found.friction_clamp.is_infinite());
    }
}

/// An interface that the bolt does not clamp lies elsewhere in the joint.
#[test]
fn an_interface_elsewhere_does_not_count() {
    let away = face(0.0, 0.0, [0.0, 0.0]);
    let closed = face(5000.0, 6000.0, [250.0, 500.0]);
    let found = slip_at(&clamp(vec![away, closed]), 0.0, 0.0);
    assert!((found.safety - 2.0).abs() < 1e-12);
}
