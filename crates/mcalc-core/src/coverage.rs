// MCalc - crates/mcalc-core/src/coverage.rs
// Limits of the model calculation: joints whose load distribution needs the FE calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The model calculation distributes the loads with rigid body mechanics
//! (VDI 2230 Blatt 2, 5.2 and 6.3.1) and passes the bolt loads to the
//! analytical single-bolt model of Blatt 1. A joint lies outside it when
//! one of the two cannot describe it:
//!
//! - bolts of different nominal diameters: the bolt forces from Eq. (11)
//!   on hold for one nominal diameter only (Blatt 2, 6.3.1.1);
//! - a moment that the bolts as point bearings cannot carry, such as a
//!   tilting moment on one bolt or along a bolt row (Blatt 2, 5.2): the
//!   interface carries it, which only the FE model represents;
//! - a countersunk head: Blatt 1 has no deformation body for a head in a
//!   cone, so its load factor rests on assumptions outside VDI 2230,
//!   while the FE model meshes the cone;
//! - a ring groove in an interface: the guideline knows no interface with
//!   a recess, the FE model meshes it;
//! - eccentric clamping wider than the limit G or G' (Blatt 1, Eq. (55);
//!   Blatt 2, 7: the limit of the analytical model that FE lifts);
//! - an interface that lifts off: beyond the opening limit F_Aab the
//!   additional bolt load grows progressively and the linear relations of
//!   Blatt 1 no longer hold (Blatt 1, 5.3.3); see `lift_off`.
//!
//! The single-bolt verification of Blatt 1 still runs with the bolt loads
//! of the FE model (Blatt 2, 7.4).

use crate::assembly::HeadKind;
use crate::calc::rigid::distribute;
use crate::calc::single::eccentric::width_limit;
use crate::calc::single::eccentric_layout::layout;
use crate::calc::single::lift_off::lift_off;
use crate::calc::CalcError;
use crate::model::Joint;

/// Why the model calculation does not cover a joint.
#[derive(Debug, Clone, PartialEq)]
pub enum Limit {
    /// The bolts have different nominal diameters.
    MixedDiameters,
    /// A moment acts that the bolts as point bearings cannot carry.
    MomentNotCarried,
    /// The fastener type of this name has a countersunk head.
    Countersunk(String),
    /// The fastener type of this name is clamped eccentrically over the
    /// width c_T (first value) beyond the limit G or G' (second value).
    EccentricWidth(String, f64, f64),
    /// The body of this name has a ring groove in its upper face.
    Groove(String),
    /// The interface at a bolt of the fastener type of this name lifts
    /// off: the largest axial load F_Amax (second value) exceeds the axial
    /// load F_Aab at the opening limit (third value).
    LiftOff(String, f64, f64),
}

/// The limits of the model calculation that the joint exceeds, empty
/// when the model calculation covers it.
pub fn limits(joint: &Joint) -> Vec<Limit> {
    let mut found = Vec::new();
    match distribute(joint) {
        Err(CalcError::MixedDiameters) => found.push(Limit::MixedDiameters),
        Err(CalcError::TorsionNotCarried | CalcError::TiltNotCarried) => {
            found.push(Limit::MomentNotCarried);
        }
        _ => {}
    }
    for body in joint.bodies.iter().filter(|body| body.groove.is_some()) {
        found.push(Limit::Groove(body.name.clone()));
    }
    for kind in joint.used_fasteners() {
        let fastener = &joint.fasteners[kind];
        if fastener.head_kind == HeadKind::Countersunk {
            found.push(Limit::Countersunk(fastener.name.clone()));
        }
        let Some(values) = &fastener.eccentric else {
            continue;
        };
        let Ok(shape) = layout(joint, kind, values) else {
            continue;
        };
        let limit = width_limit(joint, fastener.bearing_diameter());
        if shape.width > limit {
            let name = fastener.name.clone();
            found.push(Limit::EccentricWidth(name, shape.width, limit));
        }
    }
    // Lifting off is judged only where the analytical model applies.
    if found.is_empty() {
        for (kind, axial, limit) in lift_off(joint) {
            let name = joint.fasteners[kind].name.clone();
            found.push(Limit::LiftOff(name, axial, limit));
        }
    }
    found
}

/// Whether the model calculation covers the joint.
pub fn covered(joint: &Joint) -> bool {
    limits(joint).is_empty()
}
