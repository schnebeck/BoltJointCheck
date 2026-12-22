// BoltJointCheck - crates/bjc-fem/src/slip_mode_tests.rs
// The slip of an interface against limits known by hand.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{ratio, weakest, Held};

/// A ring of pairs with the radius `radius`, the pressure force `force` of
/// each and the added shear `shear`.
fn ring(radius: f64, force: f64, shear: impl Fn([f64; 3]) -> [f64; 2]) -> Vec<Held> {
    const COUNT: usize = 48;
    let pair = |index: usize| {
        let angle = std::f64::consts::TAU * index as f64 / COUNT as f64;
        let place = [radius * angle.cos(), 0.0, radius * angle.sin()];
        Held {
            place,
            area: 1.0,
            limit: force,
            shear: shear(place),
        }
    };
    (0..COUNT).map(pair).collect()
}

fn close(found: f64, expected: f64, share: f64) {
    let off = (found / expected - 1.0).abs();
    assert!(off < share, "{found} against {expected}");
}

#[test]
fn a_force_through_the_middle_shifts_the_faces() {
    let held = ring(20.0, 10.0, |_| [2.0, 0.0]);
    let mode = weakest(&held);
    close(ratio(&held, &mode), 5.0, 1e-9);
    assert!(mode.turn.abs() * 20.0 < 1e-6 * mode.a.abs());
}

#[test]
fn a_torque_turns_them_about_the_middle() {
    let held = ring(20.0, 10.0, |[x, _, z]| [-0.1 * z, 0.1 * x]);
    let mode = weakest(&held);
    close(ratio(&held, &mode), 5.0, 1e-9);
    assert!(mode.a.hypot(mode.b) < 1e-6 * mode.turn.abs() * 20.0);
}

/// The clamp force sits on an inner ring, the shear that the loads add on a
/// wide outer one with little pressure. The slip follows the friction: no
/// other centre of rotation gives a lower limit.
#[test]
fn no_other_motion_has_a_lower_limit() {
    let load = |[x, _, z]: [f64; 3]| [1.0 - 0.02 * z, 0.02 * x];
    let mut held = ring(8.0, 100.0, load);
    held.extend(ring(60.0, 1.0, load));
    let mode = weakest(&held);
    let least = ratio(&held, &mode);
    let turn = mode.turn;
    for step in -40..=40 {
        for across in -40..=40 {
            let mut other = mode;
            other.a = mode.a + 0.05 * f64::from(step) * mode.a.abs();
            other.b = mode.b + 0.05 * f64::from(across) * mode.a.abs();
            other.turn = turn;
            let found = ratio(&held, &other);
            assert!(
                !(found > 0.0 && found < least * (1.0 - 1e-4)),
                "{found} under {least}"
            );
        }
    }
    let nearest = super::solve(&held, |pair| pair.area);
    assert!(ratio(&held, &nearest) > least);
}

#[test]
fn an_interface_without_closed_pairs_has_no_motion() {
    assert_eq!(weakest(&[]), super::SlipMode::default());
}
