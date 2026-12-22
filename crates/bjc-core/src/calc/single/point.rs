// BoltJointCheck - crates/bjc-core/src/calc/single/point.rs
// Resiliences and permitted assembly preload of a fastener type without its loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.1 (resiliences) and (R7/2). The
//! values depend on the fastener type and the clamped bodies only, so they
//! exist before any load distribution.

use super::bolt_outer::widest;
use super::equations::embedding_loss;
use super::resilience::{resilience, Resilience};
use super::thermal::preload_change;
use super::tightening::{permitted_preload, preload_at};
use super::CalcError;
use crate::data::{strength, thread};
use crate::model::Joint;

/// A bolting point of one fastener type.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub resilience: Resilience,
    /// Permitted assembly preload F_Mzul in N.
    pub permitted: f64,
    /// Smallest assembly preload F_Mzul / alpha_A in N; beyond the yield
    /// point at most F_M0,2min with mu_Gmax, Eq. (166).
    pub smallest: f64,
    /// Smallest preload in service F_Vmin in N: the smallest assembly
    /// preload less the loss F_Z by embedding, (R4/1), and the loss
    /// Delta F_Vth at the operating temperatures, Eq. (117). A model with
    /// contact is calculated with it (VDI 2230 Blatt 2, 7.4, R2).
    pub service: f64,
}

/// The bolting point of the fastener type `kind` of the joint.
pub fn point(joint: &Joint, kind: usize) -> Result<Point, CalcError> {
    let fastener = joint.fasteners.get(kind).ok_or(CalcError::NoBolts)?;
    let found = thread::lookup(fastener.diameter, fastener.pitch);
    let thread = found.ok_or(CalcError::UnknownThread)?;
    let proof_stress = strength::proof_stress(fastener.strength, fastener.diameter);
    let mut shown = fastener.clone();
    shown.outer_diameter = widest(joint, kind);
    let resilience = resilience(joint, &shown, &thread)?;
    let permitted = permitted_preload(fastener, &thread, proof_stress);
    let factor = fastener.tightening_factor;
    if !(permitted.is_finite() && permitted > 0.0 && factor >= 1.0) {
        return Err(CalcError::AssemblyValue);
    }
    let rough = fastener.beyond_yield.map(|values| {
        let friction = values.friction_thread_max;
        preload_at(fastener, &thread, proof_stress, [1.0, friction])
    });
    let smallest = rough
        .map_or(f64::INFINITY, |rough| rough)
        .min(permitted / factor);
    let room = smallest - embedding_loss(fastener.embedding, resilience.bolt, resilience.parts);
    let thermal = preload_change(joint, fastener, &resilience);
    let service = room - thermal.at(room).max(0.0);
    if !(service.is_finite() && service > 0.0) {
        return Err(CalcError::AssemblyValue);
    }
    Ok(Point {
        resilience,
        permitted,
        smallest,
        service,
    })
}
