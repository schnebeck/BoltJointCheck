// BoltJointCheck - crates/bjc-fem/examples/same_mesh/bolt_springs.rs
// The stiffness matrix of a bolt as springs between its twelve places.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A spring of stiffness k between places a and b adds k to both diagonal
//! entries and -k to the entry that couples them. So the matrix K comes
//! out exactly with a spring of -K[a][b] for every coupled pair and a
//! ground spring of the row sum of K at every place. Some of these
//! stiffnesses are negative; their sum is the bolt's matrix, which is not.

use bjc_fem::beam::Matrix;

use crate::deck::{Place, Spring};

/// Entries below this share of the largest one are taken as zero.
const ZERO: f64 = 1e-12;

/// Springs between places and springs from a place to the ground.
pub type Parts = (Vec<Spring>, Vec<(Place, f64)>);

/// Springs and ground springs that make up the matrix at the places.
pub fn decompose(matrix: &Matrix, places: &[Place; 12]) -> Result<Parts, String> {
    let largest = matrix
        .iter()
        .flatten()
        .fold(0.0_f64, |found, value| found.max(value.abs()));
    let floor = ZERO * largest;
    let mut springs = Vec::new();
    let mut grounds = Vec::new();
    for row in 0..12 {
        let mut sum = 0.0;
        for column in 0..12 {
            let value = matrix[row][column];
            if value.abs() <= floor {
                continue;
            }
            sum += value;
            if column <= row {
                continue;
            }
            if places[row].0 == places[column].0 {
                return Err("a bolt that couples two axes of one node".to_string());
            }
            springs.push(Spring {
                first: places[row],
                second: places[column],
                stiffness: -value,
            });
        }
        if sum.abs() > floor {
            grounds.push((places[row], sum));
        }
    }
    Ok((springs, grounds))
}
