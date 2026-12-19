// BoltJointCheck - crates/bjc-core/src/data/thread.rs
// Metric ISO coarse threads: nominal sizes from DIN 13-1:1999-11, Table 1.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

/// Nominal diameter d, pitch P, pitch diameter d_2 and minor diameter d_3 in mm.
/// The minor diameter of M4 is 3.141 mm and no rounded pi.
#[allow(clippy::approx_constant)]
const COARSE: [[f64; 4]; 40] = [
    [1.0, 0.25, 0.838, 0.693],
    [1.1, 0.25, 0.938, 0.793],
    [1.2, 0.25, 1.038, 0.893],
    [1.4, 0.3, 1.205, 1.032],
    [1.6, 0.35, 1.373, 1.171],
    [1.8, 0.35, 1.573, 1.371],
    [2.0, 0.4, 1.740, 1.509],
    [2.2, 0.45, 1.908, 1.648],
    [2.5, 0.45, 2.208, 1.948],
    [3.0, 0.5, 2.675, 2.387],
    [3.5, 0.6, 3.110, 2.764],
    [4.0, 0.7, 3.545, 3.141],
    [4.5, 0.75, 4.013, 3.580],
    [5.0, 0.8, 4.480, 4.019],
    [6.0, 1.0, 5.350, 4.773],
    [7.0, 1.0, 6.350, 5.773],
    [8.0, 1.25, 7.188, 6.466],
    [9.0, 1.25, 8.188, 7.466],
    [10.0, 1.5, 9.026, 8.160],
    [11.0, 1.5, 10.026, 9.160],
    [12.0, 1.75, 10.863, 9.853],
    [14.0, 2.0, 12.701, 11.546],
    [16.0, 2.0, 14.701, 13.546],
    [18.0, 2.5, 16.376, 14.933],
    [20.0, 2.5, 18.376, 16.933],
    [22.0, 2.5, 20.376, 18.933],
    [24.0, 3.0, 22.051, 20.319],
    [27.0, 3.0, 25.051, 23.319],
    [30.0, 3.5, 27.727, 25.706],
    [33.0, 3.5, 30.727, 28.706],
    [36.0, 4.0, 33.402, 31.093],
    [39.0, 4.0, 36.402, 34.093],
    [42.0, 4.5, 39.077, 36.479],
    [45.0, 4.5, 42.077, 39.479],
    [48.0, 5.0, 44.752, 41.866],
    [52.0, 5.0, 48.752, 45.866],
    [56.0, 5.5, 52.428, 49.252],
    [60.0, 5.5, 56.428, 53.252],
    [64.0, 6.0, 60.103, 56.639],
    [68.0, 6.0, 64.103, 60.639],
];

/// Nominal diameter d and pitch P in mm of the fine threads of the bolt
/// standard DIN EN ISO 8765, Tables 1 and 2.
const FINE: [[f64; 2]; 24] = [
    [8.0, 1.0],
    [10.0, 1.25],
    [10.0, 1.0],
    [12.0, 1.5],
    [12.0, 1.25],
    [14.0, 1.5],
    [16.0, 1.5],
    [18.0, 1.5],
    [20.0, 2.0],
    [20.0, 1.5],
    [22.0, 1.5],
    [24.0, 2.0],
    [27.0, 2.0],
    [30.0, 2.0],
    [33.0, 2.0],
    [36.0, 3.0],
    [39.0, 3.0],
    [42.0, 3.0],
    [45.0, 3.0],
    [48.0, 3.0],
    [52.0, 4.0],
    [56.0, 4.0],
    [60.0, 4.0],
    [64.0, 4.0],
];

/// Nominal profile of DIN 13-19 with the height H = sqrt(3) / 2 * P of the
/// sharp triangle: d_2 = d - 3/4 * H and d_3 = d - 17/12 * H.
const FLANK_SHARE: f64 = 0.649_519;
const CORE_SHARE: f64 = 1.226_869;
/// The standard gives d_2 and d_3 in thousandths of a millimetre.
const TABLE_STEPS_PER_MM: f64 = 1000.0;

/// Largest difference at which a value counts as a nominal value of a table.
const SIZE_TOLERANCE: f64 = 1e-6;

fn same(value: f64, nominal: f64) -> bool {
    (value - nominal).abs() <= SIZE_TOLERANCE
}

fn table_value(value: f64) -> f64 {
    (value * TABLE_STEPS_PER_MM).round() / TABLE_STEPS_PER_MM
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thread {
    /// Nominal diameter d.
    pub d: f64,
    /// Pitch P.
    pub pitch: f64,
    /// Pitch diameter d_2.
    pub d2: f64,
    /// Minor diameter d_3.
    pub d3: f64,
}

impl Thread {
    /// Diameter d_S of the stress cross section, (d_2 + d_3) / 2.
    pub fn stress_diameter(&self) -> f64 {
        (self.d2 + self.d3) / 2.0
    }

    /// Stress cross section A_S.
    pub fn stress_area(&self) -> f64 {
        circle_area(self.stress_diameter())
    }

    /// Cross section A_d3 at the minor diameter.
    pub fn core_area(&self) -> f64 {
        circle_area(self.d3)
    }

    /// Nominal cross section A_N.
    pub fn nominal_area(&self) -> f64 {
        circle_area(self.d)
    }
}

pub fn circle_area(diameter: f64) -> f64 {
    PI / 4.0 * diameter * diameter
}

/// Coarse thread with the nominal diameter `d`, if the standard lists it.
pub fn coarse(d: f64) -> Option<Thread> {
    COARSE.iter().find(|row| same(row[0], d)).map(|row| Thread {
        d: row[0],
        pitch: row[1],
        d2: row[2],
        d3: row[3],
    })
}

/// Fine thread with the nominal diameter `d` and the pitch `pitch`, if the
/// bolt standard lists it. d_2 and d_3 follow from the nominal profile and
/// agree with the tables of DIN 13-5 to DIN 13-9.
pub fn fine(d: f64, pitch: f64) -> Option<Thread> {
    FINE.iter()
        .find(|row| same(row[0], d) && same(row[1], pitch))
        .map(|row| Thread {
            d: row[0],
            pitch: row[1],
            d2: table_value(row[0] - FLANK_SHARE * row[1]),
            d3: table_value(row[0] - CORE_SHARE * row[1]),
        })
}

/// Coarse or fine thread with the nominal diameter `d` and the pitch `pitch`.
pub fn lookup(d: f64, pitch: f64) -> Option<Thread> {
    let regular = coarse(d).filter(|thread| same(thread.pitch, pitch));
    regular.or_else(|| fine(d, pitch))
}

/// Nominal diameters in rising order.
pub fn sizes() -> impl Iterator<Item = f64> {
    COARSE.iter().map(|row| row[0])
}

/// Pitches of the nominal diameter `d`: the coarse pitch first, then the fine
/// pitches from the largest to the smallest.
pub fn pitches(d: f64) -> Vec<f64> {
    let regular = coarse(d).map(|thread| thread.pitch);
    let fine = FINE.iter().filter(|row| same(row[0], d)).map(|row| row[1]);
    regular.into_iter().chain(fine).collect()
}
