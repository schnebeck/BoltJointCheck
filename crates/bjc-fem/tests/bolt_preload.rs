// BoltJointCheck - crates/bjc-fem/tests/bolt_preload.rs
// Under preload a beam bolt is free only along its axis.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_fem::beam::{forces, stiffness, Section};
use bjc_fem::bolt_entries::split;

fn sample() -> Section {
    Section {
        axial: 4.0e5,
        bending: 4.1e7,
        shear: 3.0e6,
        torsion: 3.2e7,
        length: 30.0,
    }
}

#[test]
fn the_two_parts_make_up_the_matrix() {
    let matrix = stiffness(&sample());
    let (bent, axial) = split(&matrix);
    for row in 0..12 {
        for column in 0..12 {
            let sum = bent[row][column] + axial[row][column];
            assert!((sum - matrix[row][column]).abs() <= 1e-9 * matrix[row][column].abs());
        }
    }
}

#[test]
fn the_bent_part_lets_the_ends_move_apart_along_the_axis() {
    let (bent, _) = split(&stiffness(&sample()));
    let mut apart = [0.0; 12];
    apart[7] = 0.1;
    assert!(forces(&bent, &apart).iter().all(|force| force.abs() < 1e-9));
}

#[test]
fn the_bent_part_carries_a_turn_of_the_head() {
    let (bent, axial) = split(&stiffness(&sample()));
    let mut turned = [0.0; 12];
    turned[9] = 1e-3;
    let moment = forces(&bent, &turned)[9];
    assert!(moment > 0.0);
    assert!(forces(&axial, &turned)
        .iter()
        .all(|force| force.abs() < 1e-9));
}
