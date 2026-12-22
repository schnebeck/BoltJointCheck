// BoltJointCheck - crates/bjc-core/src/calc/single/thermal.rs
// Preload change from different thermal expansion of bolt and clamped parts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, R4 with Eq. (R4/2) and 5.4.2.3 with
//! Eq. (114) to (118).
//!
//! The joint is tightened at room temperature, 20 degC. In service every
//! part lengthens by f_T = alpha_T l Delta T, Eq. (114), with Delta T the
//! difference between its operating temperature and room temperature. The
//! bolt lengthens over the clamp length l_K, each clamped part over its
//! thickness; a washer has the temperature and the expansion coefficient
//! of the bolt. At the operating temperature the moduli E_ST of the bolt
//! and E_PT of the clamped parts are lower than at room temperature. With
//! the resiliences at the operating temperature
//!
//!   D = delta_S E_SRT / E_ST + delta_P E_PRT / E_PT
//!
//! the difference of the lengthening changes the preload by
//!
//!   Delta F'_Vth = (alpha_S Delta T_S l_K - sum alpha_i Delta T_i l_i) / D,
//!
//! Eq. (R4/2) and (118), and the lower moduli add the share of the preload
//! F_VRT at room temperature of Eq. (117):
//!
//!   Delta F_Vth = F_VRT (1 - (delta_S + delta_P) / D) + Delta F'_Vth.
//!
//! delta_P E_PRT / E_PT is delta_P with the modulus of each layer at its
//! temperature. A positive value is a loss of preload, a negative one a
//! gain.

use super::resilience::Resilience;
use crate::assembly::JointKind;
use crate::fastener::Fastener;
use crate::model::{Joint, ROOM_TEMPERATURE};

/// Expansion coefficients are given in 10^-6 / K.
const PER_KELVIN: f64 = 1.0e-6;

/// Thermal preload change of a bolt.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Thermal {
    /// Delta F'_Vth of Eq. (118), independent of the preload.
    pub change: f64,
    /// 1 - (delta_S + delta_P) / D, the share of the preload that the lower
    /// moduli take, Eq. (117).
    pub modulus_loss: f64,
}

impl Thermal {
    /// Delta F_Vth of Eq. (117) at the preload `preload` at room
    /// temperature.
    pub fn at(&self, preload: f64) -> f64 {
        preload * self.modulus_loss + self.change
    }

    /// The loss Delta F_Vth that the preload in service of `needed` asks to
    /// add at room temperature, so that `needed` is left at the operating
    /// temperature: F_VRT - Delta F_Vth(F_VRT) = needed with Eq. (117). A
    /// gain counts as none.
    pub fn loss_to_keep(&self, needed: f64) -> f64 {
        let at_room = (needed + self.change) / (1.0 - self.modulus_loss);
        (at_room - needed).max(0.0)
    }
}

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

/// Thermal preload change of a bolt of the type `fastener` with its
/// resiliences. None when a clamped body away from room temperature has
/// no expansion coefficient; the input check names it.
pub fn preload_change(joint: &Joint, fastener: &Fastener, found: &Resilience) -> Thermal {
    if !expansion_known(joint) {
        return Thermal::default();
    }
    let (parts_lengthening, clamp_length) = parts_lengthening(joint, fastener);
    let bolt_strain = fastener.expansion * PER_KELVIN * (fastener.temperature - ROOM_TEMPERATURE);
    let hot = found.bolt_hot + found.parts_hot;
    Thermal {
        change: (bolt_strain * clamp_length - parts_lengthening) / hot,
        modulus_loss: 1.0 - (found.bolt + found.parts) / hot,
    }
}
