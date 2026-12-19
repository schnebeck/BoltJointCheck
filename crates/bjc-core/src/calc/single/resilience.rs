// BoltJointCheck - crates/bjc-core/src/calc/single/resilience.rs
// Elastic resiliences of bolt and clamped parts and the load factor.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, sections 5.1.1.1, 5.1.2.1 and 5.3.1,
//! for a concentrically clamped and concentrically loaded joint.
//!
//! A tapped thread joint whose bearing surface in the interface is little
//! larger than d_W is calculated as in example B1 of the guideline: the
//! clamped parts like a through-bolt joint, w = 1, with the mean bearing
//! diameter d_Wm = (d_W + D_St) / 2. The supplement delta_PZu keeps the
//! joint coefficient of the tapped thread joint.

use crate::assembly::JointKind;
use crate::calc::CalcError;
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::model::Joint;

use super::bolt_pieces::{bolt_pieces, BoltPieces};
use super::equations::{
    cone_tangent_tapped, cone_tangent_through, limit_diameter, load_factor, tapped_supplement,
};
use super::stack::{layers, layers_at, Solid};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resilience {
    /// Clamp length l_K.
    pub clamp_length: f64,
    /// Bearing diameter of the deformation body: d_W or d_Wm.
    pub bearing: f64,
    /// Axial resilience delta_S of the bolt in mm/N.
    pub bolt: f64,
    /// Bending resilience beta_S of the bolt in 1/(N mm), Eq. (34).
    pub bolt_bending: f64,
    /// The pieces of the bolt that both resiliences sum up.
    pub pieces: BoltPieces,
    /// Resilience delta_P of the clamped parts in mm/N.
    pub parts: f64,
    /// delta_S E_SRT / E_ST with the modulus of the bolt at its operating
    /// temperature, Eq. (117).
    pub bolt_hot: f64,
    /// delta_P with the moduli of the clamped parts at their operating
    /// temperatures, delta_P E_PRT / E_PT of Eq. (117).
    pub parts_hot: f64,
    /// Supplement delta_PZu of a tapped thread joint in mm/N, Eq. (81).
    pub supplement: f64,
    /// The deformation body of delta_P.
    pub solid: Solid,
    /// Tangent of the angle phi of the substitutional deformation cone.
    pub cone_tangent: f64,
    /// Limiting diameter D_A,Gr, Eq. (39).
    pub limit_diameter: f64,
    /// Load factor Phi_K for load introduction under the head, Eq. (80).
    pub load_factor: f64,
    /// Load introduction factor n, Eq. (83); none for the loads of a rigid
    /// body model.
    pub introduction: Option<f64>,
    /// Load factor of the additional bolt load, Eq. (84).
    pub factor_bolt: f64,
    /// Load factor of the relief of the interface, (R5/1) and (R12/1).
    pub factor_clamp: f64,
}

/// Clamp length l_K: the thicknesses of all layers that the type clamps.
pub fn clamp_length(joint: &Joint, fastener: &Fastener) -> f64 {
    layers(joint, fastener)
        .iter()
        .map(|layer| layer.thickness)
        .sum()
}

/// Bearing diameter at the ends of the deformation body and its joint
/// coefficient w of Eq. (39).
fn ends(kind: JointKind, fastener: &Fastener) -> [f64; 2] {
    let head = fastener.bearing_diameter();
    match (kind, fastener.interface_bearing) {
        (JointKind::Tapped, Some(interface)) => {
            [(head + interface) / 2.0, JointKind::Through.coefficient()]
        }
        (kind, _) => [head, kind.coefficient()],
    }
}

/// Tangent of the cone angle for standard bolts, Eq. (42) to (45).
fn cone_tangent(base_diameter: f64, [bearing, coefficient]: [f64; 2], clamp_length: f64) -> f64 {
    let length_ratio = clamp_length / bearing;
    let diameter_ratio = base_diameter / bearing;
    if coefficient > 1.0 {
        cone_tangent_tapped(length_ratio, diameter_ratio)
    } else {
        cone_tangent_through(length_ratio, diameter_ratio)
    }
}

/// Resiliences of a bolting point of the type `fastener`.
pub fn resilience(
    joint: &Joint,
    fastener: &Fastener,
    thread: &Thread,
) -> Result<Resilience, CalcError> {
    resilience_with(joint, fastener, thread, false)
}

/// Resiliences of a bolting point; with `stress_thread` the free loaded
/// thread has the stress diameter d_S in place of the core diameter d_3.
pub fn resilience_with(
    joint: &Joint,
    fastener: &Fastener,
    thread: &Thread,
    stress_thread: bool,
) -> Result<Resilience, CalcError> {
    let assembly = &joint.assembly;
    let hole = fastener.hole_diameter;
    let layers = layers(joint, fastener);
    let clamp_length: f64 = layers.iter().map(|layer| layer.thickness).sum();
    let thin = layers.iter().any(|layer| layer.thickness <= 0.0);
    if thin || clamp_length <= 0.0 || fastener.shank_length > clamp_length {
        return Err(CalcError::ClampLength);
    }
    if fastener.bearing_diameter() <= hole {
        return Err(CalcError::BearingArea);
    }
    if fastener
        .interface_bearing
        .is_some_and(|interface| interface <= hole)
    {
        return Err(CalcError::BearingArea);
    }
    let ends = ends(assembly.joint_kind, fastener);
    let tangent = cone_tangent(fastener.base_diameter, ends, clamp_length);
    let outer_valid = fastener.outer_diameter > hole;
    if !outer_valid || !tangent.is_finite() || tangent <= 0.0 {
        return Err(CalcError::OuterDiameter);
    }
    let w = assembly.joint_kind.coefficient();
    let solid = Solid {
        bearing: ends[0],
        hole,
        outer: fastener.outer_diameter,
        tangent,
        coefficient: ends[1],
    };
    let limit_diameter = limit_diameter(solid.bearing, solid.coefficient, clamp_length, tangent);
    let mut pieces = bolt_pieces(joint, fastener, thread, clamp_length);
    if stress_thread {
        pieces = pieces.with_stress_thread(thread);
    }
    let bolt = pieces.resilience();
    let parts = solid.resilience(&layers);
    let bolt_hot = bolt * fastener.modulus_bolt / fastener.hot_modulus();
    let parts_hot = solid.resilience(&layers_at(joint, fastener, true));
    // Supplement delta_PZu for the load path through a tapped thread, Eq. (81).
    let supplement = tapped_supplement(w, pieces.nut.resilience());
    let load_factor = load_factor(parts, supplement, bolt, parts);
    let [bolt_share, clamp_share] = assembly.introduction.factors(clamp_length);
    Ok(Resilience {
        clamp_length,
        bearing: solid.bearing,
        bolt,
        bolt_bending: pieces.bending(),
        pieces,
        parts,
        bolt_hot,
        parts_hot,
        supplement,
        solid,
        cone_tangent: tangent,
        limit_diameter,
        load_factor,
        introduction: assembly.introduction.factor(clamp_length),
        factor_bolt: bolt_share * load_factor,
        factor_clamp: clamp_share * load_factor,
    })
}
