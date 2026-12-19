// BoltJointCheck - crates/bjc-core/src/data/tolerance.rs
// Limits of size of metric threads in the tolerance classes 6g and 6H.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: DIN ISO 965-1:2017-05, Table 1 (fundamental deviations), Table 2
//! (T_D1), Table 3 (T_d), Table 4 (T_D2) and Table 5 (T_d2), tolerance
//! grade 6 each. The bolt thread has the tolerance position g, the internal
//! thread the position H with the fundamental deviation zero.

use super::thread::Thread;

const MICROMETRE: f64 = 0.001;
const TOLERANCE: f64 = 1e-9;
/// Height of the thread overlap of the basic profile over P, twice:
/// D_1 = d - 1.0825 P (DIN 13-1:1999-11).
const MINOR_SHARE: f64 = 1.082_532;

/// By pitch P in mm: fundamental deviation es of g, T_d and T_D1 in
/// micrometres. Zero stands for a tolerance the standard does not give.
const BY_PITCH: [[f64; 4]; 25] = [
    [0.2, -17.0, 56.0, 0.0],
    [0.25, -18.0, 67.0, 0.0],
    [0.3, -18.0, 75.0, 85.0],
    [0.35, -19.0, 85.0, 100.0],
    [0.4, -19.0, 95.0, 112.0],
    [0.45, -20.0, 100.0, 125.0],
    [0.5, -20.0, 106.0, 140.0],
    [0.6, -21.0, 125.0, 160.0],
    [0.7, -22.0, 140.0, 180.0],
    [0.75, -22.0, 140.0, 190.0],
    [0.8, -24.0, 150.0, 200.0],
    [1.0, -26.0, 180.0, 236.0],
    [1.25, -28.0, 212.0, 265.0],
    [1.5, -32.0, 236.0, 300.0],
    [1.75, -34.0, 265.0, 335.0],
    [2.0, -38.0, 280.0, 375.0],
    [2.5, -42.0, 335.0, 450.0],
    [3.0, -48.0, 375.0, 500.0],
    [3.5, -53.0, 425.0, 560.0],
    [4.0, -60.0, 475.0, 600.0],
    [4.5, -63.0, 500.0, 670.0],
    [5.0, -71.0, 530.0, 710.0],
    [5.5, -75.0, 560.0, 750.0],
    [6.0, -80.0, 600.0, 800.0],
    [8.0, -100.0, 710.0, 1000.0],
];

/// By diameter over `[0]` up to and including `[1]` and by pitch `[2]`:
/// T_D2 and T_d2 in micrometres. Zero stands for a tolerance the standard
/// does not give.
const BY_DIAMETER: [[f64; 5]; 47] = [
    [0.99, 1.4, 0.2, 0.0, 48.0],
    [0.99, 1.4, 0.25, 0.0, 53.0],
    [0.99, 1.4, 0.3, 75.0, 56.0],
    [1.4, 2.8, 0.2, 0.0, 50.0],
    [1.4, 2.8, 0.25, 0.0, 56.0],
    [1.4, 2.8, 0.35, 85.0, 63.0],
    [1.4, 2.8, 0.4, 90.0, 67.0],
    [1.4, 2.8, 0.45, 95.0, 71.0],
    [2.8, 5.6, 0.35, 90.0, 67.0],
    [2.8, 5.6, 0.5, 100.0, 75.0],
    [2.8, 5.6, 0.6, 112.0, 85.0],
    [2.8, 5.6, 0.7, 118.0, 90.0],
    [2.8, 5.6, 0.75, 118.0, 90.0],
    [2.8, 5.6, 0.8, 125.0, 95.0],
    [5.6, 11.2, 0.75, 132.0, 100.0],
    [5.6, 11.2, 1.0, 150.0, 112.0],
    [5.6, 11.2, 1.25, 160.0, 118.0],
    [5.6, 11.2, 1.5, 180.0, 132.0],
    [11.2, 22.4, 1.0, 160.0, 118.0],
    [11.2, 22.4, 1.25, 180.0, 132.0],
    [11.2, 22.4, 1.5, 190.0, 140.0],
    [11.2, 22.4, 1.75, 200.0, 150.0],
    [11.2, 22.4, 2.0, 212.0, 160.0],
    [11.2, 22.4, 2.5, 224.0, 170.0],
    [22.4, 45.0, 1.0, 170.0, 125.0],
    [22.4, 45.0, 1.5, 200.0, 150.0],
    [22.4, 45.0, 2.0, 224.0, 170.0],
    [22.4, 45.0, 3.0, 265.0, 200.0],
    [22.4, 45.0, 3.5, 280.0, 212.0],
    [22.4, 45.0, 4.0, 300.0, 224.0],
    [22.4, 45.0, 4.5, 315.0, 236.0],
    [45.0, 90.0, 1.5, 212.0, 160.0],
    [45.0, 90.0, 2.0, 236.0, 180.0],
    [45.0, 90.0, 3.0, 280.0, 212.0],
    [45.0, 90.0, 4.0, 315.0, 236.0],
    [45.0, 90.0, 5.0, 335.0, 250.0],
    [45.0, 90.0, 5.5, 355.0, 265.0],
    [45.0, 90.0, 6.0, 375.0, 280.0],
    [90.0, 180.0, 2.0, 250.0, 190.0],
    [90.0, 180.0, 3.0, 300.0, 224.0],
    [90.0, 180.0, 4.0, 335.0, 250.0],
    [90.0, 180.0, 6.0, 400.0, 300.0],
    [90.0, 180.0, 8.0, 450.0, 335.0],
    [180.0, 355.0, 3.0, 335.0, 250.0],
    [180.0, 355.0, 4.0, 375.0, 280.0],
    [180.0, 355.0, 6.0, 425.0, 315.0],
    [180.0, 355.0, 8.0, 475.0, 355.0],
];

/// Limits of size that weaken the engagement of bolt thread and internal
/// thread, in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// Smallest major diameter d_min of the bolt thread.
    pub major_min: f64,
    /// Smallest pitch diameter d_2min of the bolt thread.
    pub pitch_min: f64,
    /// Largest pitch diameter D_2max of the internal thread.
    pub internal_pitch_max: f64,
    /// Largest minor diameter D_1max of the internal thread.
    pub internal_minor_max: f64,
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < TOLERANCE
}

/// Minor diameter D_1 of the internal thread of the basic profile.
pub fn internal_minor(thread: &Thread) -> f64 {
    thread.d - MINOR_SHARE * thread.pitch
}

/// Limits of the pairing 6g with 6H; none if the standard gives no
/// tolerance of grade 6 for the thread.
pub fn limits(thread: &Thread) -> Option<Limits> {
    let by_pitch = BY_PITCH.iter().find(|row| same(row[0], thread.pitch))?;
    let by_diameter = BY_DIAMETER.iter().find(|row| {
        thread.d > row[0] && thread.d <= row[1] + TOLERANCE && same(row[2], thread.pitch)
    })?;
    let [_, deviation, major, internal_minor_width] = *by_pitch;
    let [_, _, _, internal_pitch_width, pitch_width] = *by_diameter;
    if internal_minor_width == 0.0 || internal_pitch_width == 0.0 {
        return None;
    }
    Some(Limits {
        major_min: thread.d + (deviation - major) * MICROMETRE,
        pitch_min: thread.d2 + (deviation - pitch_width) * MICROMETRE,
        internal_pitch_max: thread.d2 + internal_pitch_width * MICROMETRE,
        internal_minor_max: internal_minor(thread) + internal_minor_width * MICROMETRE,
    })
}
