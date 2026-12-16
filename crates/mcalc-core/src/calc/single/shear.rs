// MCalc - crates/mcalc-core/src/calc/single/shear.rs
// Shearing of the bolt and bearing pressure on the hole wall after slipping.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, R12 with Eq. (R12/5) to (R12/7) and
//! 5.5.6.3 with Eq. (219), (220) and (222).
//!
//! An overload that overcomes the friction in the interface, or a fitted
//! bolt, lets the bolt carry the transverse load F_Q in shear and press
//! on the hole walls. The cross-section A_tau = d_tau^2 pi / 4 lies in an
//! interface, Eq. (219): the shank with d_tau = d, the fitted shank with
//! d_tau = d_P, or the thread with the stress cross-section A_S; for a
//! stainless steel bolt of DIN EN ISO 3506-1 always A_S. The
//! smallest cross-section of all interfaces governs and takes the whole
//! F_Qmax, (R12/5); a bolt sheared in several interfaces counts as sheared
//! in one. The shear strength is tau_B = (tau_B / R_m) R_m with the ratio
//! of Table 7 and the nominal tensile strength R_m,nom of the class,
//! (R12/6-2), as example B2 of the guideline takes 0.62 * 1000 N/mm^2 for
//! class 10.9; S_A = tau_B / tau_Qmax >= 1.1, (R12/7).
//!
//! The bearing pressure on the hole wall of a clamped body of thickness h
//! is held without plastic deformation up to h d_tau R_p0,2, Eq. (222),
//! with the smaller proof stress of body and bolt. Every clamped body
//! carries the whole F_Qmax; the body with the internal thread of a tapped
//! thread joint holds the bolt in its thread and is left out, and so is a
//! body whose material has no proof stress.

use crate::assembly::JointKind;
use crate::calc::rigid::distribute;
use crate::data::strength;
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::model::Joint;
use crate::shank::CrossSection;

/// Least safety against shearing S_A, (R12/7).
pub const SHEAR_SAFETY_REQUIRED: f64 = 1.1;

/// Bearing pressure on the hole wall of one clamped body, Eq. (222).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleBearing {
    /// Index of the body in the joint.
    pub body: usize,
    /// Bearing length h: the thickness of the body around the bolt.
    pub thickness: f64,
    /// Proof stress R_p0,2 that limits the pressure: the smaller one of
    /// body and bolt.
    pub proof_stress: f64,
    /// Safety S_L = h d_tau R_p0,2 / F_Qmax.
    pub safety: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shear {
    /// Index of the bolt with the largest transverse load among its type.
    pub bolt: usize,
    /// Largest transverse load F_Qmax of a bolt in N.
    pub load: f64,
    /// Diameter d_tau of the governing cross-section in an interface.
    pub diameter: f64,
    /// Shear cross-section A_tau in mm^2, Eq. (219).
    pub area: f64,
    /// Shear stress tau_Qmax, (R12/5).
    pub stress: f64,
    /// Shear strength tau_B of the bolt, (R12/6-2).
    pub strength: f64,
    /// Safety against shearing S_A, (R12/7).
    pub safety: f64,
    /// Hole wall with the smallest safety; none without a clamped body.
    pub bearing: Option<HoleBearing>,
}

/// Depths of the interfaces below the head bearing surface: between two
/// adjacent bodies, measured through the washer under the head.
fn interface_depths(joint: &Joint, fastener: &Fastener) -> Vec<f64> {
    let washer = fastener.washer_head.as_ref().map_or(0.0, |w| w.thickness);
    let sunk = fastener.sunk_depth();
    let top = joint.bodies.len().saturating_sub(1);
    let mut depth = washer - sunk;
    let mut found = Vec::new();
    for body in joint.bodies.iter().rev().take(top) {
        depth += body.thickness;
        found.push(depth);
    }
    found
}

/// Diameter and area of the bolt at `depth` below the head bearing surface.
/// A stainless steel bolt always counts with the stress cross-section,
/// since the strength of its shank is not known, 5.5.6.3. A hollow bolt
/// loses the area of its bore.
fn section(fastener: &Fastener, thread: &Thread, depth: f64) -> (f64, f64) {
    let stainless = fastener.strength.stainless().is_some();
    let diameter = match fastener.shank_diameter_at(depth) {
        Some(diameter) if !stainless => diameter,
        _ => thread.stress_diameter(),
    };
    let bore = fastener.bore_diameter();
    (diameter, CrossSection { diameter, bore }.area())
}

/// Hole wall of the clamped body with the smallest safety.
fn hole_bearing(
    joint: &Joint,
    fastener: &Fastener,
    diameter: f64,
    load: f64,
) -> Option<HoleBearing> {
    let bolt_proof = strength::proof_stress(fastener.strength, fastener.diameter);
    let unclamped = match joint.assembly.joint_kind {
        JointKind::Through => 0,
        JointKind::Tapped => 1,
    };
    let top = joint.bodies.len().saturating_sub(1);
    let sunk = fastener.sunk_depth();
    let bearing = |(index, body): (usize, &crate::model::Body)| {
        let thickness = body.thickness - if index == top { sunk } else { 0.0 };
        let proof_stress = body.material.known_proof_stress()?.min(bolt_proof);
        Some(HoleBearing {
            body: index,
            thickness,
            proof_stress,
            safety: thickness * diameter * proof_stress / load,
        })
    };
    let bodies = joint.bodies.iter().enumerate().skip(unclamped);
    bodies
        .filter_map(bearing)
        .min_by(|a, b| a.safety.total_cmp(&b.safety))
}

/// Shearing and hole bearing of the bolts of the type `fastener` under the
/// transverse loads `loads`, one for each bolt; none without a transverse
/// load or without an interface.
pub fn shear(joint: &Joint, fastener: &Fastener, thread: &Thread, loads: &[f64]) -> Option<Shear> {
    let (bolt, load) = loads
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    if load <= 0.0 {
        return None;
    }
    let depths = interface_depths(joint, fastener);
    let sections = depths.iter().map(|depth| section(fastener, thread, *depth));
    let (diameter, area) = sections.min_by(|a, b| a.1.total_cmp(&b.1))?;
    let ratio = strength::shear_ratio(fastener.strength);
    let strength = ratio * strength::nominal_tensile_strength(fastener.strength);
    let stress = load / area;
    Some(Shear {
        bolt,
        load,
        diameter,
        area,
        stress,
        strength,
        safety: strength / stress,
        bearing: hole_bearing(joint, fastener, diameter, load),
    })
}

/// Transverse loads of the bolts of the type `kind` from the rigid body
/// model; empty when it cannot distribute the loads of the joint.
pub fn rigid_shears(joint: &Joint, kind: usize) -> Vec<f64> {
    let Ok((_, loads)) = distribute(joint) else {
        return Vec::new();
    };
    let bolts = joint.bolts();
    let of_kind = bolts
        .iter()
        .zip(&loads)
        .filter(|(bolt, _)| bolt.fastener == kind);
    of_kind.map(|(_, load)| load.shear_magnitude()).collect()
}
