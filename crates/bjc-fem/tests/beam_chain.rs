// BoltJointCheck - crates/bjc-fem/tests/beam_chain.rs
// A chain of beam pieces and end springs acts like one beam on its ends.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_fem::beam::{stiffness, Matrix, Section};
use bjc_fem::beam_chain::{chain, Link};

fn section(length: f64) -> Section {
    Section {
        axial: 2.0e5 * 50.0 / length,
        bending: 2.0e5 * 200.0,
        shear: 8.0e4 * 45.0,
        torsion: 8.0e4 * 400.0,
        length,
    }
}

fn largest(matrix: &Matrix) -> f64 {
    matrix.iter().flatten().fold(0.0_f64, |a, b| a.max(b.abs()))
}

#[test]
fn two_halves_make_the_whole_beam() {
    let whole = stiffness(&section(30.0));
    let halves = chain(&[Link::Beam(section(15.0)), Link::Beam(section(15.0))]);
    let scale = largest(&whole);
    for row in 0..12 {
        for column in 0..12 {
            let apart = (whole[row][column] - halves[row][column]).abs();
            assert!(apart < 1e-9 * scale, "{row} {column}");
        }
    }
}

#[test]
fn end_springs_add_their_bending_resilience() {
    // A pure moment about x at the head with the foot held: the rotation is
    // the sum of the resiliences of beam and springs.
    let beam = section(30.0);
    let rotational = 1.0e7;
    let spring = Link::Spring {
        axial: 1.0e6,
        bending: rotational,
        torsion: 1.0e8,
    };
    let matrix = chain(&[spring, Link::Beam(beam), spring]);
    // Condense the head to its rotation about x with all other head
    // motions free and the foot held: invert the head block.
    let mut block = [[0.0; 6]; 6];
    for row in 0..6 {
        for column in 0..6 {
            block[row][column] = matrix[6 + row][6 + column];
        }
    }
    let rotation = solve(block, 3);
    let expected = 30.0 / beam.bending + 2.0 / rotational;
    // Free head displacement lets the beam rotate under the moment alone.
    assert!(
        (rotation - expected).abs() < 1e-6 * expected,
        "{rotation} {expected}"
    );
}

/// Motion at `place` under a unit load at `place`.
fn solve(mut block: [[f64; 6]; 6], place: usize) -> f64 {
    let mut load = [0.0; 6];
    load[place] = 1.0;
    for pivot in 0..6 {
        let top = block[pivot];
        for row in pivot + 1..6 {
            let factor = block[row][pivot] / top[pivot];
            let pairs = block[row].iter_mut().zip(top.iter()).skip(pivot);
            for (value, upper) in pairs {
                *value -= factor * upper;
            }
            load[row] -= factor * load[pivot];
        }
    }
    let mut motion = [0.0; 6];
    for row in (0..6).rev() {
        let known: f64 = (row + 1..6)
            .map(|column| block[row][column] * motion[column])
            .sum();
        motion[row] = (load[row] - known) / block[row][row];
    }
    motion[place]
}
