// BoltJointCheck - crates/bjc-core/src/data/strength.rs
// Bolt strength: minimum values of the property classes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Property classes: steel bolts DIN EN ISO 898-1:2013-05, Table 3, with
//! the lower yield point R_eL of the classes 4.6 and 5.6 as proof stress;
//! stainless steel bolts DIN EN ISO 3506-1:2020-08, Table 2, with R_mf and
//! R_pf of the whole bolt for every diameter; shear strength ratios
//! VDI 2230 Blatt 1:2015-11, Table 7.
//!
//! Materials: strengths at room temperature DIN EN 10269:2014-02, Table 4,
//! for bars, NiCr20TiAl Table 5, each for diameters up to 65 mm or more;
//! Young's modulus Table A.1, expansion coefficient up to 100 degC Table
//! A.2. Where these tables leave a value out, it is the one of VDI 2230
//! Blatt 1: modulus and expansion of 42CrMo4 after the tempering steels of
//! Table A9, the expansion of X22CrMoV12-1 up to 200 degC from Table A10.
//! TiAl6V4 has all its values from Table A9.
//!
//! The shear strength ratio of a material is the lowest value of its kind in
//! Table 6: 0.65 for tempering steel and strengthened austenite, 0.8 for
//! solution annealed austenite, 0.6 for titanium. NiCr20TiAl has
//! tau_B / R_m = 650 / 1000 of Table A9.

use crate::assembly::StrengthClass;
use crate::data::hot_moduli::{self, Row};
use crate::fastener::BOLT_EXPANSION;

/// Young's modulus E and expansion coefficient alpha_T in 10^-6 / K of
/// austenitic stainless steel, X5CrNi18-10 (1.4301); VDI 2230 Blatt 1,
/// Table A9, and DIN EN 10269 agree.
const STAINLESS: [f64; 2] = [200_000.0, 16.0];

/// The same of the steels of the property classes 4.6 to 12.9.
const STEEL: [f64; 2] = [205_000.0, BOLT_EXPANSION];

/// The same of the heat-resistant tempering steels of DIN EN 10269.
const TEMPERING: [f64; 2] = [211_000.0, 11.1];

/// Largest thread of DIN EN ISO 898-1 and DIN EN ISO 3506-1, M39.
const LARGEST_CLASS: f64 = 39.0;

/// Diameter up to which the bars of DIN EN 10269 have the strengths here.
const LARGEST_BAR: f64 = 65.0;

/// Diameter up to which the lower values of class 8.8 apply.
const SMALL_DIAMETER_LIMIT: f64 = 16.0;

/// Minimum tensile strength R_m and minimum yield point or 0.2 % proof
/// stress R_p0,2 in N/mm^2, shear strength ratio tau_B / R_m; class 8.8 up
/// to `SMALL_DIAMETER_LIMIT`.
fn values(class: StrengthClass) -> [f64; 3] {
    match class {
        StrengthClass::Class46 => [400.0, 240.0, 0.70],
        StrengthClass::Class56 => [500.0, 300.0, 0.70],
        StrengthClass::Class88 => [800.0, 640.0, 0.65],
        StrengthClass::Class109 => [1040.0, 940.0, 0.62],
        StrengthClass::Class129 => [1220.0, 1100.0, 0.60],
        StrengthClass::A2Class50 | StrengthClass::A4Class50 => [500.0, 210.0, 0.80],
        StrengthClass::A2Class70 | StrengthClass::A4Class70 => [700.0, 450.0, 0.72],
        StrengthClass::A2Class80 | StrengthClass::A4Class80 => [800.0, 600.0, 0.68],
        StrengthClass::CrMo25 => [600.0, 440.0, 0.65],
        StrengthClass::CrMo42 => [860.0, 730.0, 0.65],
        StrengthClass::CrMoV21 => [700.0, 550.0, 0.65],
        StrengthClass::CrMoV40 => [850.0, 700.0, 0.65],
        StrengthClass::X22CrMoV => [800.0, 600.0, 0.65],
        StrengthClass::X5CrNi => [500.0, 190.0, 0.80],
        StrengthClass::X5CrNiMo => [500.0, 200.0, 0.80],
        StrengthClass::X6NiCrTi => [900.0, 600.0, 0.65],
        StrengthClass::NiCr20TiAl => [1000.0, 600.0, 0.65],
        StrengthClass::TiAl6V4 => [890.0, 820.0, 0.60],
    }
}

/// Young's modulus E_S in N/mm^2 and expansion coefficient alpha_S in
/// 10^-6 / K.
fn elastic(class: StrengthClass) -> [f64; 2] {
    match class {
        _ if class.stainless().is_some() => STAINLESS,
        StrengthClass::X5CrNi | StrengthClass::X5CrNiMo => STAINLESS,
        StrengthClass::CrMo25 | StrengthClass::CrMoV21 | StrengthClass::CrMoV40 => TEMPERING,
        StrengthClass::X22CrMoV => [216_000.0, 11.0],
        StrengthClass::X6NiCrTi => [211_000.0, 17.0],
        StrengthClass::NiCr20TiAl => [216_000.0, 12.9],
        StrengthClass::TiAl6V4 => [110_000.0, 8.6],
        _ => STEEL,
    }
}

/// Largest nominal diameter for which the source states the strengths of
/// `class`; none where it names no limit.
pub fn largest_diameter(class: StrengthClass) -> Option<f64> {
    match class {
        StrengthClass::TiAl6V4 => None,
        _ if class.number().is_some() => Some(LARGEST_BAR),
        _ => Some(LARGEST_CLASS),
    }
}

/// Minimum 0.2 % proof stress R_p0,2min in N/mm^2 for the nominal diameter `d`.
pub fn proof_stress(class: StrengthClass, d: f64) -> f64 {
    match class {
        StrengthClass::Class88 if d > SMALL_DIAMETER_LIMIT => 660.0,
        _ => values(class)[1],
    }
}

/// Minimum tensile strength R_m,min in N/mm^2 for the nominal diameter `d`.
pub fn tensile_strength(class: StrengthClass, d: f64) -> f64 {
    match class {
        StrengthClass::Class88 if d > SMALL_DIAMETER_LIMIT => 830.0,
        _ => values(class)[0],
    }
}

/// Nominal tensile strength R_m,nom in N/mm^2: one hundred times the first
/// number of a steel class, otherwise the minimum value.
pub fn nominal_tensile_strength(class: StrengthClass) -> f64 {
    match class {
        StrengthClass::Class109 => 1000.0,
        StrengthClass::Class129 => 1200.0,
        _ => values(class)[0],
    }
}

/// Shearing strength ratio tau_B / R_m of the bolt.
pub fn shear_ratio(class: StrengthClass) -> f64 {
    values(class)[2]
}

/// Young's modulus E_S of the bolt material of `class` in N/mm^2.
pub fn bolt_modulus(class: StrengthClass) -> f64 {
    elastic(class)[0]
}

/// Expansion coefficient alpha_S of the bolt material of `class` in
/// 10^-6 / K.
pub fn bolt_expansion(class: StrengthClass) -> f64 {
    elastic(class)[1]
}

/// The row of VDI 2230 Blatt 1, Table A10, for the decrease of Young's
/// modulus with temperature. A steel that the table does not name takes the
/// row of its kind, which is an assumption; for titanium there is none.
pub fn hot_row(class: StrengthClass) -> Option<&'static Row> {
    let named = class.number().and_then(hot_moduli::row_of);
    match class {
        _ if named.is_some() => named,
        StrengthClass::TiAl6V4 => None,
        _ if elastic(class) == STAINLESS => Some(&hot_moduli::AUSTENITIC),
        _ => Some(&hot_moduli::FERRITIC),
    }
}
