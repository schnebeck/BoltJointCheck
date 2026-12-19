// BoltJointCheck - crates/bjc-core/src/data/strength.rs
// Bolt strength: minimum values of the property classes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sources: steel bolts DIN EN ISO 898-1:2013-05, Table 3; stainless steel
//! bolts DIN EN ISO 3506-1:2020-08, Table 2, with R_mf and R_pf of the
//! whole bolt for every diameter; shear strength ratios VDI 2230
//! Blatt 1:2015-11, Table 7.

use crate::assembly::StrengthClass;

/// Young's modulus E and expansion coefficient alpha_T in 10^-6 / K of
/// austenitic stainless steel, X5 CrNi 18-10 (1.4301) of VDI 2230
/// Blatt 1:2015-11, Table A9.
const STAINLESS_MODULUS: f64 = 200_000.0;
const STAINLESS_EXPANSION: f64 = 16.0;

/// Young's modulus of tempering steel, the material of the classes 8.8 to
/// 12.9.
const STEEL_MODULUS: f64 = 205_000.0;

/// Diameter up to which the lower values of class 8.8 apply.
const SMALL_DIAMETER_LIMIT: f64 = 16.0;

/// Minimum 0.2 % proof stress R_p0,2min in N/mm^2 for the nominal diameter `d`.
pub fn proof_stress(class: StrengthClass, d: f64) -> f64 {
    match (class, class.stainless()) {
        (_, Some(50)) => 210.0,
        (_, Some(70)) => 450.0,
        (_, Some(_)) => 600.0,
        (StrengthClass::Class88, _) if d <= SMALL_DIAMETER_LIMIT => 640.0,
        (StrengthClass::Class88, _) => 660.0,
        (StrengthClass::Class109, _) => 940.0,
        _ => 1100.0,
    }
}

/// Minimum tensile strength R_m,min in N/mm^2 for the nominal diameter `d`.
pub fn tensile_strength(class: StrengthClass, d: f64) -> f64 {
    if let Some(number) = class.stainless() {
        return 10.0 * f64::from(number);
    }
    match class {
        StrengthClass::Class88 if d <= SMALL_DIAMETER_LIMIT => 800.0,
        StrengthClass::Class88 => 830.0,
        StrengthClass::Class109 => 1040.0,
        _ => 1220.0,
    }
}

/// Nominal tensile strength R_m,nom in N/mm^2: one hundred times the first
/// number of the class, for stainless steel the minimum value.
pub fn nominal_tensile_strength(class: StrengthClass) -> f64 {
    if let Some(number) = class.stainless() {
        return 10.0 * f64::from(number);
    }
    match class {
        StrengthClass::Class88 => 800.0,
        StrengthClass::Class109 => 1000.0,
        _ => 1200.0,
    }
}

/// Shearing strength ratio tau_B / R_m of the bolt, Table 7.
pub fn shear_ratio(class: StrengthClass) -> f64 {
    match (class, class.stainless()) {
        (_, Some(50)) => 0.80,
        (_, Some(70)) => 0.72,
        (_, Some(_)) => 0.68,
        (StrengthClass::Class88, _) => 0.65,
        (StrengthClass::Class109, _) => 0.62,
        _ => 0.60,
    }
}

/// Young's modulus E_S of the bolt material of `class` in N/mm^2.
pub fn bolt_modulus(class: StrengthClass) -> f64 {
    match class.stainless() {
        Some(_) => STAINLESS_MODULUS,
        None => STEEL_MODULUS,
    }
}

/// Expansion coefficient alpha_S of the bolt material of `class` in
/// 10^-6 / K.
pub fn bolt_expansion(class: StrengthClass) -> f64 {
    match class.stainless() {
        Some(_) => STAINLESS_EXPANSION,
        None => crate::fastener::BOLT_EXPANSION,
    }
}
