// BoltJointCheck - crates/bjc-core/src/data/fastener.rs
// Clearance holes and head bearing diameters of standard bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sources:
//! - Clearance holes d_h, medium series: DIN EN 20273:1992-02.
//! - Bearing diameter d_w min of hexagon head bolts: DIN EN ISO 4014:2022-10,
//!   Tables 1 to 6, product grade A up to M24 and product grade B above.
//! - Bearing diameter d_w min of hexagon socket head cap screws:
//!   DIN EN ISO 4762:2004-06, Tables 1a to 1c.
//! - Head height k, nominal size, of hexagon head bolts: DIN EN ISO
//!   4014:2022-10, Tables 1 to 6, row k; product grades A and B
//!   give the same value where both list a size. M7 is left out as in the
//!   bearing diameters. The head height k max of socket head cap screws
//!   equals d: DIN EN ISO 4762:2004-06, Tables 1a to 1c.

use crate::assembly::HeadKind;

/// Nominal diameter d and clearance hole d_h of the medium series in mm.
const HOLE_MEDIUM: [[f64; 2]; 37] = [
    [1.0, 1.2],
    [1.2, 1.4],
    [1.4, 1.6],
    [1.6, 1.8],
    [1.8, 2.1],
    [2.0, 2.4],
    [2.5, 2.9],
    [3.0, 3.4],
    [3.5, 3.9],
    [4.0, 4.5],
    [4.5, 5.0],
    [5.0, 5.5],
    [6.0, 6.6],
    [7.0, 7.6],
    [8.0, 9.0],
    [10.0, 11.0],
    [12.0, 13.5],
    [14.0, 15.5],
    [16.0, 17.5],
    [18.0, 20.0],
    [20.0, 22.0],
    [22.0, 24.0],
    [24.0, 26.0],
    [27.0, 30.0],
    [30.0, 33.0],
    [33.0, 36.0],
    [36.0, 39.0],
    [39.0, 42.0],
    [42.0, 45.0],
    [45.0, 48.0],
    [48.0, 52.0],
    [52.0, 56.0],
    [56.0, 62.0],
    [60.0, 66.0],
    [64.0, 70.0],
    [68.0, 74.0],
    [72.0, 78.0],
];

/// Nominal diameter d and bearing diameter d_w min of hexagon head bolts in mm.
const BEARING_HEXAGON: [[f64; 2]; 29] = [
    [1.6, 2.54],
    [2.0, 3.34],
    [2.5, 4.34],
    [3.0, 4.84],
    [3.5, 5.34],
    [4.0, 6.20],
    [5.0, 7.20],
    [6.0, 8.88],
    [8.0, 11.63],
    [10.0, 14.63],
    [12.0, 16.63],
    [14.0, 19.64],
    [16.0, 22.49],
    [18.0, 25.34],
    [20.0, 28.19],
    [22.0, 31.71],
    [24.0, 33.61],
    [27.0, 38.00],
    [30.0, 42.75],
    [33.0, 46.55],
    [36.0, 51.11],
    [39.0, 55.86],
    [42.0, 59.95],
    [45.0, 64.70],
    [48.0, 69.45],
    [52.0, 74.20],
    [56.0, 78.66],
    [60.0, 83.41],
    [64.0, 88.16],
];

/// Nominal diameter d and bearing diameter d_w min of socket head cap screws in mm.
const BEARING_SOCKET: [[f64; 2]; 20] = [
    [1.6, 2.72],
    [2.0, 3.48],
    [2.5, 4.18],
    [3.0, 5.07],
    [4.0, 6.53],
    [5.0, 8.03],
    [6.0, 9.38],
    [8.0, 12.33],
    [10.0, 15.33],
    [12.0, 17.23],
    [14.0, 20.17],
    [16.0, 23.17],
    [20.0, 28.87],
    [24.0, 34.81],
    [30.0, 43.61],
    [36.0, 52.54],
    [42.0, 61.34],
    [48.0, 70.34],
    [56.0, 82.26],
    [64.0, 94.26],
];

/// Nominal diameter d and head height k, nominal size, of hexagon head bolts in mm.
const HEAD_HEIGHT_HEXAGON: [[f64; 2]; 29] = [
    [1.6, 1.1],
    [2.0, 1.4],
    [2.5, 1.7],
    [3.0, 2.0],
    [3.5, 2.4],
    [4.0, 2.8],
    [5.0, 3.5],
    [6.0, 4.0],
    [8.0, 5.3],
    [10.0, 6.4],
    [12.0, 7.5],
    [14.0, 8.8],
    [16.0, 10.0],
    [18.0, 11.5],
    [20.0, 12.5],
    [22.0, 14.0],
    [24.0, 15.0],
    [27.0, 17.0],
    [30.0, 18.7],
    [33.0, 21.0],
    [36.0, 22.5],
    [39.0, 25.0],
    [42.0, 26.0],
    [45.0, 28.0],
    [48.0, 30.0],
    [52.0, 33.0],
    [56.0, 35.0],
    [60.0, 38.0],
    [64.0, 40.0],
];

/// Largest difference at which a diameter counts as a nominal size of a table.
const SIZE_TOLERANCE: f64 = 1e-6;

fn lookup(table: &[[f64; 2]], d: f64) -> Option<f64> {
    table
        .iter()
        .find(|row| (row[0] - d).abs() <= SIZE_TOLERANCE)
        .map(|row| row[1])
}

/// Clearance hole d_h of the medium series for the nominal diameter `d`.
pub fn hole_medium(d: f64) -> Option<f64> {
    lookup(&HOLE_MEDIUM, d)
}

/// Smallest bearing diameter d_w of a standard bolt with the nominal
/// diameter `d`. A countersunk head has no flat bearing surface.
pub fn bearing_diameter(head: HeadKind, d: f64) -> Option<f64> {
    match head {
        HeadKind::Hexagon => lookup(&BEARING_HEXAGON, d),
        HeadKind::Socket => lookup(&BEARING_SOCKET, d),
        HeadKind::Countersunk => None,
    }
}

/// Head height k of a standard bolt with the nominal diameter `d`: the
/// nominal size of a hexagon head, d for a socket head. A countersunk head
/// takes its height from its own data.
pub fn head_height(head: HeadKind, d: f64) -> Option<f64> {
    match head {
        HeadKind::Hexagon => lookup(&HEAD_HEIGHT_HEXAGON, d),
        HeadKind::Socket => (d.is_finite() && d > 0.0).then_some(d),
        HeadKind::Countersunk => None,
    }
}
