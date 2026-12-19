// BoltJointCheck - crates/bjc-core/src/data/parts.rs
// Dimensions of nuts and plain washers from the product standards.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sources:
//! - DIN EN ISO 4032:2023-12, Tables 1, 2, A.1 and A.2: hexagon nuts, type 1.
//!   The nuts with fine thread of DIN EN ISO 8673 have the same bearing
//!   diameters within 0.05 mm and the same heights.
//! - DIN EN ISO 7089:2000-11, Tables 1 and 2: plain washers, normal series,
//!   product grade A.

/// Nominal diameter d, smallest bearing diameter d_w and largest height m of
/// a hexagon nut in mm.
const NUT: [[f64; 3]; 29] = [
    [1.6, 2.54, 1.3],
    [2.0, 3.34, 1.6],
    [2.5, 4.34, 2.0],
    [3.0, 4.84, 2.4],
    [3.5, 5.34, 2.8],
    [4.0, 6.20, 3.2],
    [5.0, 7.20, 4.7],
    [6.0, 8.88, 5.2],
    [8.0, 11.63, 6.8],
    [10.0, 14.63, 8.4],
    [12.0, 16.63, 10.8],
    [14.0, 19.64, 12.8],
    [16.0, 22.49, 14.8],
    [18.0, 24.85, 15.8],
    [20.0, 27.70, 18.0],
    [22.0, 31.35, 19.4],
    [24.0, 33.25, 21.5],
    [27.0, 38.00, 23.8],
    [30.0, 42.75, 25.6],
    [33.0, 46.55, 28.7],
    [36.0, 51.11, 31.0],
    [39.0, 55.86, 33.4],
    [42.0, 59.95, 34.0],
    [45.0, 64.70, 36.0],
    [48.0, 69.45, 38.0],
    [52.0, 74.20, 42.0],
    [56.0, 78.66, 45.0],
    [60.0, 83.41, 48.0],
    [64.0, 88.16, 51.0],
];

/// Nominal diameter d, hole diameter d_1, outside diameter d_2 and thickness h
/// of a plain washer in mm, each as the nominal size.
const WASHER: [[f64; 4]; 29] = [
    [1.6, 1.7, 4.0, 0.3],
    [2.0, 2.2, 5.0, 0.3],
    [2.5, 2.7, 6.0, 0.5],
    [3.0, 3.2, 7.0, 0.5],
    [3.5, 3.7, 8.0, 0.5],
    [4.0, 4.3, 9.0, 0.8],
    [5.0, 5.3, 10.0, 1.0],
    [6.0, 6.4, 12.0, 1.6],
    [8.0, 8.4, 16.0, 1.6],
    [10.0, 10.5, 20.0, 2.0],
    [12.0, 13.0, 24.0, 2.5],
    [14.0, 15.0, 28.0, 2.5],
    [16.0, 17.0, 30.0, 3.0],
    [18.0, 19.0, 34.0, 3.0],
    [20.0, 21.0, 37.0, 3.0],
    [22.0, 23.0, 39.0, 3.0],
    [24.0, 25.0, 44.0, 4.0],
    [27.0, 28.0, 50.0, 4.0],
    [30.0, 31.0, 56.0, 4.0],
    [33.0, 34.0, 60.0, 5.0],
    [36.0, 37.0, 66.0, 5.0],
    [39.0, 42.0, 72.0, 6.0],
    [42.0, 45.0, 78.0, 8.0],
    [45.0, 48.0, 85.0, 8.0],
    [48.0, 52.0, 92.0, 8.0],
    [52.0, 56.0, 98.0, 8.0],
    [56.0, 62.0, 105.0, 10.0],
    [60.0, 66.0, 110.0, 10.0],
    [64.0, 70.0, 115.0, 10.0],
];

/// Largest difference at which a diameter counts as a nominal size of a table.
const SIZE_TOLERANCE: f64 = 1e-6;

fn row<const N: usize>(table: &'static [[f64; N]], d: f64) -> Option<&'static [f64; N]> {
    table
        .iter()
        .find(|row| (row[0] - d).abs() <= SIZE_TOLERANCE)
}

/// Bearing diameter d_w and height m of the nut for the nominal diameter `d`.
pub fn nut(d: f64) -> Option<[f64; 2]> {
    row(&NUT, d).map(|row| [row[1], row[2]])
}

/// Hole diameter d_1, outside diameter d_2 and thickness h of the washer for
/// the nominal diameter `d`.
pub fn washer(d: f64) -> Option<[f64; 3]> {
    row(&WASHER, d).map(|row| [row[1], row[2], row[3]])
}
