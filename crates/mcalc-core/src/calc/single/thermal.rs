// MCalc - crates/mcalc-core/src/calc/single/thermal.rs
// Preload change from different thermal expansion of bolt and clamped parts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, R4 with Eq. (R4/2) and 5.4.2.3 with
//! Eq. (114) and (118).
//!
//! The joint is tightened at room temperature, 20 degC. In service every
//! part lengthens by f_T = alpha_T l Delta T, Eq. (114), with Delta T the
//! difference between its operating temperature and room temperature. The
//! bolt lengthens over the clamp length l_K, each clamped part over its
//! thickness; a washer has the temperature and the expansion coefficient
//! of the bolt. The difference of the lengthening changes the preload by
//!
//!   Delta F_Vth = (alpha_S Delta T_S l_K - sum alpha_i Delta T_i l_i)
//!                 / (delta_S + delta_P),
//!
//! Eq. (R4/2) and (118) with the moduli at room temperature, that is
//! E_RT / E_T = 1: the guideline's simplification for moduli that change
//! little, since the moduli at the operating temperature are not known.
//! A positive value is a loss of preload, a negative one a gain.

use crate::assembly::JointKind;
use crate::fastener::Fastener;
use crate::model::{Joint, ROOM_TEMPERATURE};

/// Expansion coefficients are given in 10^-6 / K.
const PER_KELVIN: f64 = 1.0e-6;

/// True when every body away from room temperature has an expansion
/// coefficient.
pub fn expansion_known(joint: &Joint) -> bool {
    let mut warm = joint
        .bodies
        .iter()
        .filter(|body| body.temperature != ROOM_TEMPERATURE);
    warm.all(|body| body.material.known_expansion().is_some())
}

/// Thermal lengthening of the clamped parts of a bolt of the type
/// `fastener` in mm, from the head downwards, and their total thickness.
fn parts_lengthening(joint: &Joint, fastener: &Fastener) -> (f64, f64) {
    let bolt_strain = fastener.expansion * PER_KELVIN * (fastener.temperature - ROOM_TEMPERATURE);
    let unclamped = match joint.assembly.joint_kind {
        JointKind::Through => 0,
        JointKind::Tapped => 1,
    };
    let top = joint.bodies.len().saturating_sub(1);
    let sunk = fastener.sunk_depth();
    let mut length = 0.0;
    let mut lengthening = 0.0;
    for washer in fastener.washers(joint.assembly.joint_kind) {
        length += washer.thickness;
        lengthening += bolt_strain * washer.thickness;
    }
    for (index, body) in joint.bodies.iter().enumerate().skip(unclamped) {
        let thickness = body.thickness - if index == top { sunk } else { 0.0 };
        let strain = body.material.expansion * PER_KELVIN * (body.temperature - ROOM_TEMPERATURE);
        length += thickness;
        lengthening += strain * thickness;
    }
    (lengthening, length)
}

/// Preload change Delta F_Vth in N of a bolt of the type `fastener` with
/// the resiliences `bolt` delta_S and `parts` delta_P in mm/N.
/// Zero when a clamped body away from room temperature has no expansion
/// coefficient; the input check names it.
pub fn preload_change(joint: &Joint, fastener: &Fastener, bolt: f64, parts: f64) -> f64 {
    if !expansion_known(joint) {
        return 0.0;
    }
    let (parts_lengthening, clamp_length) = parts_lengthening(joint, fastener);
    let bolt_strain = fastener.expansion * PER_KELVIN * (fastener.temperature - ROOM_TEMPERATURE);
    (bolt_strain * clamp_length - parts_lengthening) / (bolt + parts)
}
