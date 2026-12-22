// BoltJointCheck - crates/bjc-core/src/data/hot_strength.rs
// Proof stress of the bolt materials at the operating temperature.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Materials: DIN EN 10269:2014-02, Table 6, for diameters up to 60 mm or
//! more, NiCr20TiAl Table 7: smallest 0.2 % proof stress at 50 to 650 degC.
//!
//! Stainless bolts of the property classes 70 and 80: DIN EN ISO
//! 3506-1:2020-08, Table A.1, share of the value at room temperature at 100
//! to 400 degC, guide values. For the class 50 the standard refers to the
//! solution annealed steels of DIN EN 10269; A2 then takes the row of
//! X5CrNi18-10, A4 that of X5CrNiMo17-12-2.
//!
//! Steel bolts of the classes 4.6 to 12.9 keep their strength up to 150 degC
//! (DIN EN ISO 898-1:2013-05, Annex B). For higher temperatures the standard
//! gives no strengths, nor does VDI 2230 Blatt 1 for titanium bolts.
//!
//! Between two temperatures the value is linear, from that at 20 degC on.

use crate::assembly::StrengthClass;
use crate::data::strength::proof_stress;

/// Temperature in degC of the strengths at room temperature.
const ROOM: f64 = 20.0;
/// First temperature of the rows of DIN EN 10269 and their step in degC.
const FIRST: f64 = 50.0;
const STEP: f64 = 50.0;
/// Temperature in degC up to which steel bolts keep their strength.
const STEEL_LIMIT: f64 = 150.0;
/// Largest diameter in mm of the row of 42CrMo4.
const LARGEST_42: f64 = 60.0;
/// Shares of DIN EN ISO 3506-1, Table A.1, for the austenitic grades.
const STAINLESS: [[f64; 2]; 4] = [[100.0, 0.85], [200.0, 0.80], [300.0, 0.75], [400.0, 0.70]];

const X5CRNI: &[f64] = &[
    177.0, 155.0, 140.0, 127.0, 118.0, 110.0, 104.0, 98.0, 95.0, 92.0, 90.0,
];
const X5CRNIMO: &[f64] = &[
    191.0, 175.0, 158.0, 145.0, 135.0, 127.0, 120.0, 115.0, 112.0, 110.0, 108.0,
];

/// The row of DIN EN 10269 for the class; none for one it does not list.
fn row(class: StrengthClass) -> Option<&'static [f64]> {
    match class {
        StrengthClass::CrMo25 => Some(&[
            435.0, 428.0, 420.0, 412.0, 392.0, 363.0, 333.0, 304.0, 275.0, 235.0,
        ]),
        StrengthClass::CrMo42 => Some(&[
            720.0, 702.0, 677.0, 640.0, 602.0, 562.0, 518.0, 475.0, 420.0, 375.0,
        ]),
        StrengthClass::CrMoV21 => Some(&[
            542.0, 530.0, 515.0, 500.0, 480.0, 460.0, 435.0, 410.0, 380.0, 350.0,
        ]),
        StrengthClass::CrMoV40 => Some(&[
            687.0, 670.0, 647.0, 631.0, 608.0, 593.0, 577.0, 554.0, 523.0, 470.0, 400.0, 293.0,
        ]),
        StrengthClass::X22CrMoV => Some(&[
            585.0, 560.0, 545.0, 530.0, 505.0, 480.0, 450.0, 420.0, 380.0, 335.0,
        ]),
        StrengthClass::X5CrNi | StrengthClass::A2Class50 => Some(X5CRNI),
        StrengthClass::X5CrNiMo | StrengthClass::A4Class50 => Some(X5CRNIMO),
        StrengthClass::X6NiCrTi => Some(&[
            592.0, 580.0, 570.0, 560.0, 550.0, 540.0, 530.0, 520.0, 510.0, 490.0, 460.0, 430.0,
            380.0,
        ]),
        StrengthClass::NiCr20TiAl => Some(&[
            595.0, 586.0, 577.0, 568.0, 564.0, 560.0, 550.0, 540.0, 530.0, 520.0, 510.0, 500.0,
            480.0,
        ]),
        _ => None,
    }
}

/// Temperatures in degC with the proof stress in N/mm^2 that belongs to
/// each, from room temperature up.
fn points(class: StrengthClass, d: f64) -> Vec<[f64; 2]> {
    let cold = proof_stress(class, d);
    let mut found = vec![[ROOM, cold]];
    let unlisted = class == StrengthClass::CrMo42 && d > LARGEST_42;
    if unlisted || class == StrengthClass::TiAl6V4 {
        return found;
    }
    match row(class) {
        Some(row) => {
            let hot = |(at, value): (usize, &f64)| [FIRST + STEP * at as f64, *value];
            found.extend(row.iter().enumerate().map(hot));
        }
        None if class.stainless().is_some() => {
            found.extend(STAINLESS.map(|[at, share]| [at, share * cold]));
        }
        None => found.push([STEEL_LIMIT, cold]),
    }
    found
}

/// Highest temperature in degC with a known proof stress.
pub fn limit(class: StrengthClass, d: f64) -> f64 {
    points(class, d).last().map_or(ROOM, |point| point[0])
}

/// Smallest 0.2 % proof stress R_p0,2/T in N/mm^2 at the temperature in
/// degC; none above `limit`. Below room temperature it is that of room
/// temperature.
pub fn hot_proof_stress(class: StrengthClass, d: f64, temperature: f64) -> Option<f64> {
    let points = points(class, d);
    if temperature <= ROOM {
        return Some(points[0][1]);
    }
    let upper = points.iter().position(|point| point[0] >= temperature)?;
    let [[t0, r0], [t1, r1]] = [points[upper - 1], points[upper]];
    Some(r0 + (r1 - r0) * (temperature - t0) / (t1 - t0))
}
