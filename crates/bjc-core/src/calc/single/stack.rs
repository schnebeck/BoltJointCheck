// BoltJointCheck - crates/bjc-core/src/calc/single/stack.rs
// Clamped layers of a bolting point and the deformation body through them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, section 5.1.2.1, Eq. (46) to (50) and
//! note 3 with Eq. (52) and (53).
//!
//! The deformation body is a cone under the head, a cone above the nut of a
//! through-bolt joint and a sleeve where the cones reach the diameter D_A.
//! Parts of different Young's moduli cut it into component bodies: each
//! cone section starts with the large diameter of the section before it,
//! Eq. (52), and the resiliences of all sections add up, Eq. (53).

use super::equations::{cone_resilience, sleeve_resilience};
use crate::assembly::JointKind;
use crate::fastener::Fastener;
use crate::model::Joint;

/// One clamped part on the way from the head bearing surface downwards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub thickness: f64,
    /// Young's modulus of the part.
    pub modulus: f64,
}

/// The parts that a bolt of the type `fastener` clamps, from the head
/// downwards: washer under the head, the
/// bodies from the last one down, washer under the nut. A counterbore or
/// the countersink of a countersunk head shortens the uppermost body. The first body of a tapped thread joint
/// carries the internal thread and is not clamped.
pub fn layers(joint: &Joint, fastener: &Fastener) -> Vec<Layer> {
    layers_at(joint, fastener, false)
}

/// The layers of `layers` with the moduli at the operating temperatures
/// when `hot`: E_PT of each body, a washer with the decrease of the bolt.
pub fn layers_at(joint: &Joint, fastener: &Fastener, hot: bool) -> Vec<Layer> {
    let kind = joint.assembly.joint_kind;
    let washer_ratio = match hot {
        true => fastener.hot_modulus() / fastener.modulus_bolt,
        false => 1.0,
    };
    let unclamped = match kind {
        JointKind::Through => 0,
        JointKind::Tapped => 1,
    };
    let washer = |washer: &crate::fittings::Washer| Layer {
        thickness: washer.thickness,
        modulus: washer.modulus * washer_ratio,
    };
    let sunk = fastener.sunk_depth();
    let top = joint.bodies.len().saturating_sub(1);
    let body = |(index, body): (usize, &crate::model::Body)| Layer {
        thickness: body.thickness - if index == top { sunk } else { 0.0 },
        modulus: match hot {
            true => body.hot_modulus(),
            false => body.material.modulus,
        },
    };
    let bodies = joint.bodies.iter().enumerate().skip(unclamped).rev();
    let mut found: Vec<Layer> = fastener.washer_head.iter().map(washer).collect();
    found.extend(bodies.map(body));
    found.extend(fastener.nut_washer(kind).map(washer));
    found
}

/// Deformation body: diameters, cone angle and joint coefficient w.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solid {
    /// Bearing diameter d_W at the ends of the body.
    pub bearing: f64,
    /// Hole diameter d_h.
    pub hole: f64,
    /// Substitutional outside diameter D_A.
    pub outer: f64,
    /// Tangent of the cone angle.
    pub tangent: f64,
    /// Joint coefficient w: 1 with a cone at both ends, 2 with one cone.
    pub coefficient: f64,
}

impl Solid {
    /// Cone section of the length `length` that starts with `start`, Eq. (46).
    fn cone(&self, start: f64, length: f64, modulus: f64) -> f64 {
        cone_resilience(start, length, self.hole, self.tangent, modulus)
    }

    /// Sleeve section, Eq. (49).
    fn sleeve(&self, length: f64, modulus: f64) -> f64 {
        sleeve_resilience(length, self.outer, self.hole, modulus)
    }

    /// Cone height l_V, Eq. (47), for the clamp length `clamp_length`.
    pub(super) fn cone_height(&self, clamp_length: f64) -> f64 {
        let free = (self.outer - self.bearing) / (2.0 * self.tangent);
        free.clamp(0.0, self.coefficient * clamp_length / 2.0)
    }

    /// Resilience delta_P of the layers, Eq. (53).
    pub fn resilience(&self, layers: &[Layer]) -> f64 {
        let clamp_length: f64 = layers.iter().map(|layer| layer.thickness).sum();
        let upper = self.cone_height(clamp_length);
        // Start of the cone above the nut; a tapped thread joint has none.
        let lower = match self.coefficient > 1.0 {
            true => clamp_length,
            false => clamp_length - upper,
        };
        let grown = |height: f64| self.bearing + 2.0 * height * self.tangent;
        let mut from = 0.0;
        let mut sum = 0.0;
        for layer in layers {
            let to = from + layer.thickness;
            let modulus = layer.modulus;
            let cut = |low: f64, high: f64| (to.min(high) - from.max(low)).max(0.0);
            sum += self.cone(grown(from.min(upper)), cut(0.0, upper), modulus);
            sum += self.sleeve(cut(upper, lower), modulus);
            let below = clamp_length - to.max(lower);
            sum += self.cone(grown(below), cut(lower, clamp_length), modulus);
            from = to;
        }
        sum
    }
}
