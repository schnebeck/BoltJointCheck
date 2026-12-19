// BoltJointCheck - crates/bjc-core/src/data/countersunk.rs
// Head sizes, countersinks and breaking forces of countersunk screws.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sources:
//! - DIN EN ISO 10642:2026-06, Tables 1 and 2: hexagon socket countersunk
//!   head screws, head diameter d_k theoretical max., actual max. and min.,
//!   head height k max.; Table 3: gauge diameter D_a max. of the transition
//!   from head to shank; countersink angle 90 deg.
//! - DIN EN ISO 10642:2026-06, Table 5: minimum ultimate tensile loads of
//!   the screws with reduced loadability, 80 % of the values of ISO 898-1,
//!   steel property classes 8.8, 10.9 and 12.9.
//! - DIN 74-1:2000-11, Table 3: countersink form F for ISO 10642, hole
//!   d_1 H13, countersink diameter d_2 H13, depth t_1 approximately, angle
//!   90 deg +- 1 deg.

use crate::assembly::StrengthClass;

/// Included angle of the head cone and of the countersink in degrees.
pub const ANGLE: f64 = 90.0;

/// Nominal diameter d, head diameter d_k theoretical max., actual max. and
/// actual min., head height k max. and transition diameter D_a max. in mm.
const HEAD: [[f64; 6]; 10] = [
    [3.0, 6.72, 5.81, 5.54, 1.86, 3.30],
    [4.0, 8.96, 7.96, 7.53, 2.48, 4.40],
    [5.0, 11.20, 10.07, 9.43, 3.10, 5.50],
    [6.0, 13.44, 12.16, 11.34, 3.72, 6.60],
    [8.0, 17.92, 16.43, 15.24, 4.96, 8.54],
    [10.0, 22.40, 20.69, 19.22, 6.20, 10.62],
    [12.0, 26.88, 24.81, 23.12, 7.44, 13.50],
    [14.0, 30.80, 28.31, 26.52, 8.40, 15.50],
    [16.0, 33.60, 30.61, 29.01, 8.80, 17.50],
    [20.0, 40.32, 36.75, 35.40, 10.16, 22.00],
];

/// Nominal diameter d, hole d_1, countersink diameter d_2 and depth t_1 of
/// the countersink form F in mm.
const SINK: [[f64; 4]; 10] = [
    [3.0, 3.4, 7.5, 1.8],
    [4.0, 4.5, 10.0, 2.4],
    [5.0, 5.5, 12.5, 3.1],
    [6.0, 6.6, 14.5, 3.6],
    [8.0, 9.0, 19.0, 4.6],
    [10.0, 11.0, 23.5, 6.0],
    [12.0, 13.5, 28.0, 7.0],
    [14.0, 15.5, 32.0, 8.0],
    [16.0, 17.5, 35.0, 8.5],
    [20.0, 22.0, 41.5, 9.5],
];

/// Nominal diameter d and minimum ultimate tensile load in N of the classes
/// 8.8, 10.9 and 12.9 with reduced loadability.
const BREAKING: [[f64; 4]; 10] = [
    [3.0, 3_220.0, 4_190.0, 4_910.0],
    [4.0, 5_620.0, 7_300.0, 8_640.0],
    [5.0, 9_120.0, 11_800.0, 13_900.0],
    [6.0, 12_900.0, 16_800.0, 19_700.0],
    [8.0, 23_400.0, 30_500.0, 35_800.0],
    [10.0, 37_100.0, 48_300.0, 56_600.0],
    [12.0, 54_000.0, 70_200.0, 82_400.0],
    [14.0, 73_900.0, 96_800.0, 113_000.0],
    [16.0, 101_000.0, 130_000.0, 154_000.0],
    [20.0, 163_000.0, 204_000.0, 239_000.0],
];

/// Largest difference at which a diameter counts as a nominal size of a table.
const SIZE_TOLERANCE: f64 = 1e-6;

fn row<const N: usize>(table: &'static [[f64; N]], d: f64) -> Option<&'static [f64; N]> {
    table
        .iter()
        .find(|row| (row[0] - d).abs() <= SIZE_TOLERANCE)
}

/// Head diameters d_k theoretical max., actual max. and actual min., head
/// height k max. and transition diameter D_a max. for the nominal diameter.
pub fn head(d: f64) -> Option<[f64; 5]> {
    row(&HEAD, d).map(|row| [row[1], row[2], row[3], row[4], row[5]])
}

/// Hole d_1, countersink diameter d_2 and depth t_1 of the countersink
/// form F for the nominal diameter.
pub fn countersink(d: f64) -> Option<[f64; 3]> {
    row(&SINK, d).map(|row| [row[1], row[2], row[3]])
}

/// Minimum ultimate tensile load of a screw with reduced loadability.
pub fn breaking_force(class: StrengthClass, d: f64) -> Option<f64> {
    let column = match class {
        StrengthClass::Class88 => 1,
        StrengthClass::Class109 => 2,
        StrengthClass::Class129 => 3,
        _ => return None,
    };
    row(&BREAKING, d).map(|row| row[column])
}

/// Nominal diameters with a table entry.
pub fn sizes() -> impl Iterator<Item = f64> {
    HEAD.iter().map(|row| row[0])
}
