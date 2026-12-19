// BoltJointCheck - crates/bjc-core/src/data/heads.rs
// Widths of bolt heads and nuts from the product standards.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sources:
//! - Width across flats s, nominal size = max, of hexagon nuts: DIN EN ISO
//!   4032:2023-12, Tables 1, 2, A.1 and A.2. Hexagon head bolts of DIN EN
//!   ISO 4014:2022-10 have the same s and d_w at every size their Tables 1
//!   and 2 list (M1,6 to M12).
//! - Head diameter d_k max of hexagon socket head cap screws with plain
//!   knurled head: DIN EN ISO 4762:2004-06, Tables 1a to 1c, row d_k max.

use crate::assembly::HeadKind;

/// Nominal diameter d and width across flats s of a hexagon in mm.
const ACROSS_FLATS: [[f64; 2]; 30] = [
    [1.6, 3.2],
    [2.0, 4.0],
    [2.5, 5.0],
    [3.0, 5.5],
    [3.5, 6.0],
    [4.0, 7.0],
    [5.0, 8.0],
    [6.0, 10.0],
    [7.0, 11.0],
    [8.0, 13.0],
    [10.0, 16.0],
    [12.0, 18.0],
    [14.0, 21.0],
    [16.0, 24.0],
    [18.0, 27.0],
    [20.0, 30.0],
    [22.0, 34.0],
    [24.0, 36.0],
    [27.0, 41.0],
    [30.0, 46.0],
    [33.0, 50.0],
    [36.0, 55.0],
    [39.0, 60.0],
    [42.0, 65.0],
    [45.0, 70.0],
    [48.0, 75.0],
    [52.0, 80.0],
    [56.0, 85.0],
    [60.0, 90.0],
    [64.0, 95.0],
];

/// Nominal diameter d and head diameter d_k of a socket head in mm.
const SOCKET_HEAD: [[f64; 2]; 20] = [
    [1.6, 3.0],
    [2.0, 3.8],
    [2.5, 4.5],
    [3.0, 5.5],
    [4.0, 7.0],
    [5.0, 8.5],
    [6.0, 10.0],
    [8.0, 13.0],
    [10.0, 16.0],
    [12.0, 18.0],
    [14.0, 21.0],
    [16.0, 24.0],
    [20.0, 30.0],
    [24.0, 36.0],
    [30.0, 45.0],
    [36.0, 54.0],
    [42.0, 63.0],
    [48.0, 72.0],
    [56.0, 84.0],
    [64.0, 96.0],
];

/// Largest difference at which a diameter counts as a nominal size of a table.
const SIZE_TOLERANCE: f64 = 1e-6;

fn lookup(table: &[[f64; 2]], d: f64) -> Option<f64> {
    table
        .iter()
        .find(|row| (row[0] - d).abs() <= SIZE_TOLERANCE)
        .map(|row| row[1])
}

/// Width across flats s of a hexagon head or nut for the nominal diameter `d`.
pub fn across_flats(d: f64) -> Option<f64> {
    lookup(&ACROSS_FLATS, d)
}

/// Width of a standard head for the nominal diameter `d`: s of a hexagon,
/// d_k of a socket head. A countersunk head takes its sizes from its own data.
pub fn head_width(head: HeadKind, d: f64) -> Option<f64> {
    match head {
        HeadKind::Hexagon => across_flats(d),
        HeadKind::Socket => lookup(&SOCKET_HEAD, d),
        HeadKind::Countersunk => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_of_m10() {
        assert_eq!(head_width(HeadKind::Hexagon, 10.0), Some(16.0));
        assert_eq!(head_width(HeadKind::Socket, 10.0), Some(16.0));
        assert_eq!(head_width(HeadKind::Countersunk, 10.0), None);
        assert_eq!(across_flats(22.0), Some(34.0));
        assert_eq!(head_width(HeadKind::Socket, 22.0), None);
    }

    #[test]
    fn widths_grow_with_the_size() {
        for table in [&ACROSS_FLATS[..], &SOCKET_HEAD[..]] {
            for pair in table.windows(2) {
                assert!(pair[0][0] < pair[1][0] && pair[0][1] < pair[1][1]);
            }
        }
    }
}
