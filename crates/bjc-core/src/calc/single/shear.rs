// BoltJointCheck - crates/bjc-core/src/calc/single/shear.rs
// Shearing of the bolt and bearing pressure on the hole wall after slipping.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, R12 with Eq. (R12/5) to (R12/7),
//! 5.5.6.1, 5.5.6.2 with Eq. (214) and 5.5.6.3 with Eq. (219) to (223).
//!
//! An overload that overcomes the friction in the interface, or a fitted
//! bolt, lets the bolt carry the transverse load F_Q in shear and press
//! on the hole walls. The cross-section A_tau = d_tau^2 pi / 4 lies in an
//! interface, Eq. (219): the shank with d_tau = d, the fitted shank with
//! d_tau = d_P, or the thread with the stress cross-section A_S; for a
//! stainless steel bolt of DIN EN ISO 3506-1 always A_S. The bolt shears
//! in as many interfaces as transmit the transverse load, q_F, at most in
//! all interfaces along it; the load capacity is the sum of those of the
//! interfaces (5.5.6.1), counted with the smallest cross-sections:
//! tau_Qmax = F_Qmax / sum A_tau, (R12/5). The shear strength is tau_B =
//! (tau_B / R_m) R_m with the ratio of Table 7 and the nominal tensile
//! strength R_m,nom of the class, (R12/6-2), as example B2 of the
//! guideline takes 0.62 * 1000 N/mm^2 for class 10.9. A row of bolts in
//! coarse holes carries beta_1 of it, Eq. (214): S_A = beta_1 tau_B /
//! tau_Qmax >= 1.1, (R12/7).
//!
//! Under axial and transverse load together Eq. (221) asks (F_Smax /
//! F_Szul)^2 + (F_Qmax / F_QzulS)^2 <= 1 where both ratios reach 0.25,
//! with F_QzulS = beta_1 A_tau tau_B / S_A of Eq. (220) at S_A = 1.1. The
//! guideline takes F_Szul from its reference [52] without an equation;
//! BoltJointCheck takes the yield load R_p0,2min A_0 of the bolt, the limit of R8.
//!
//! The bearing pressure on the hole wall of a clamped body of thickness h
//! is held without plastic deformation up to h d_tau R_p0,2, Eq. (222),
//! with the smaller proof stress of body and bolt; a highly preloaded
//! joint that keeps the distances e_0 to e_3 holds 2.5 times that, Eq.
//! (223), see `crate::shearing`. Every clamped body carries the whole
//! F_Qmax; the body with the internal thread of a tapped thread joint
//! holds the bolt in its thread and is left out, and so is a body whose
//! material has no proof stress. The bolt presses on the wall in service, so
//! the proof stress is that at the operating temperature. A body for which
//! it is not known is held against the value at room temperature and counts
//! as unproven, see `crate::hot_body`.

use crate::assembly::JointKind;
use crate::calc::rigid::distribute;
use crate::data::strength;
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::model::Joint;
use crate::shank::CrossSection;

/// Least safety against shearing S_A, (R12/7).
pub const SHEAR_SAFETY_REQUIRED: f64 = 1.1;
/// Ratio from which the interaction of Eq. (221) is checked.
const INTERACTION_FROM: f64 = 0.25;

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
    /// Factor of Eq. (223) on Eq. (222): 1, 2.5 or 1.25.
    pub factor: f64,
    /// Safety S_L = factor h d_tau R_p0,2 / F_Qmax.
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
    /// Number of interfaces in which the bolt shears.
    pub planes: usize,
    /// Shear cross-section A_tau in mm^2, Eq. (219), summed over the
    /// interfaces in which the bolt shears.
    pub area: f64,
    /// Shear stress tau_Qmax, (R12/5).
    pub stress: f64,
    /// Shear strength tau_B of the bolt, (R12/6-2).
    pub strength: f64,
    /// Reduction beta_1 of a row of bolts in coarse holes, Eq. (214).
    pub reduction: f64,
    /// Safety against shearing S_A = beta_1 tau_B / tau_Qmax, (R12/7).
    pub safety: f64,
    /// Interaction of axial and transverse load, Eq. (221); none where
    /// one of the two ratios stays below 0.25.
    pub interaction: Option<f64>,
    /// Hole wall with the smallest safety; none without a clamped body.
    pub bearing: Option<HoleBearing>,
    /// Largest of the proof stresses that the hot bodies need whose value
    /// at the operating temperature is not known; none without such a body
    /// and for one that fails without it.
    pub unproven_proof: Option<f64>,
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

/// Hole walls of the clamped bodies.
fn hole_bearings(
    joint: &Joint,
    fastener: &Fastener,
    diameter: f64,
    [load, factor]: [f64; 2],
) -> Vec<HoleBearing> {
    let bolt_proof = fastener.working_proof_stress();
    let unclamped = match joint.assembly.joint_kind {
        JointKind::Through => 0,
        JointKind::Tapped => 1,
    };
    let top = joint.bodies.len().saturating_sub(1);
    let sunk = fastener.sunk_depth();
    let bearing = |(index, body): (usize, &crate::model::Body)| {
        let thickness = body.thickness - if index == top { sunk } else { 0.0 };
        let cold = body.material.known_proof_stress()?;
        let proof_stress = body.working_proof_stress().unwrap_or(cold).min(bolt_proof);
        Some(HoleBearing {
            body: index,
            thickness,
            proof_stress,
            factor,
            safety: factor * thickness * diameter * proof_stress / load,
        })
    };
    let bodies = joint.bodies.iter().enumerate().skip(unclamped);
    bodies.filter_map(bearing).collect()
}

/// Largest proof stress that a hole wall needs whose body has no known
/// value at its operating temperature and holds with that of room
/// temperature.
fn unproven_proof(joint: &Joint, walls: &[HoleBearing]) -> Option<f64> {
    let open = walls.iter().filter(|wall| {
        let known = joint.bodies[wall.body].working_proof_stress().is_some();
        !known && wall.safety >= 1.0
    });
    open.map(|wall| wall.proof_stress / wall.safety)
        .max_by(f64::total_cmp)
}

/// Interaction of Eq. (221) with the ratios `ratios` of axial and
/// transverse load; none where one of them stays below 0.25.
fn interaction(ratios: [f64; 2]) -> Option<f64> {
    let [axial, transverse] = ratios;
    let both = axial >= INTERACTION_FROM && transverse >= INTERACTION_FROM;
    both.then_some(axial * axial + transverse * transverse)
}

/// Shearing and hole bearing of the bolts of the type `fastener` under the
/// transverse loads `loads`, one for each bolt, with the largest bolt load
/// `bolt_load` F_Smax; none without a transverse load or without an
/// interface.
pub fn shear(
    joint: &Joint,
    fastener: &Fastener,
    thread: &Thread,
    loads: &[f64],
    bolt_load: f64,
) -> Option<Shear> {
    let (bolt, load) = loads
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    if load <= 0.0 {
        return None;
    }
    let depths = interface_depths(joint, fastener);
    let mut sections: Vec<(f64, f64)> = depths
        .iter()
        .map(|depth| section(fastener, thread, *depth))
        .collect();
    sections.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (diameter, _) = *sections.first()?;
    let transmitting = joint.assembly.interfaces.round().max(1.0) as usize;
    let planes = transmitting.min(sections.len());
    let area: f64 = sections.iter().take(planes).map(|(_, area)| area).sum();
    let ratio = strength::shear_ratio(fastener.strength);
    let cold = strength::nominal_tensile_strength(fastener.strength);
    let strength = ratio * cold * fastener.hot_strength_share();
    let stress = load / area;
    let reduction = fastener.shearing.reduction(fastener.diameter);
    let safety = reduction * strength / stress;
    let proof = fastener.working_proof_stress();
    let yield_load = proof * fastener.smallest_section(thread).area();
    let ratios = [bolt_load / yield_load, SHEAR_SAFETY_REQUIRED / safety];
    let single = joint.bolts().len() == 1 && planes == 1;
    let factor = fastener.shearing.bearing_factor(single);
    let walls = hole_bearings(joint, fastener, diameter, [load, factor]);
    let by_safety = |a: &HoleBearing, b: &HoleBearing| a.safety.total_cmp(&b.safety);
    Some(Shear {
        bolt,
        load,
        diameter,
        planes,
        area,
        stress,
        strength,
        reduction,
        safety,
        interaction: interaction(ratios),
        unproven_proof: unproven_proof(joint, &walls),
        bearing: walls.into_iter().min_by(by_safety),
    })
}

/// Transverse loads of the bolts of the type `kind` from the rigid body
/// model; none when it cannot distribute the loads of the joint.
pub fn rigid_shears(joint: &Joint, kind: usize) -> Option<Vec<f64>> {
    let (_, loads) = distribute(joint).ok()?;
    let bolts = joint.bolts();
    let of_kind = bolts
        .iter()
        .zip(&loads)
        .filter(|(bolt, _)| bolt.fastener == kind);
    Some(of_kind.map(|(_, load)| load.shear_magnitude()).collect())
}
