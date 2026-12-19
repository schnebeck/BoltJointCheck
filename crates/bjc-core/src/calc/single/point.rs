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

use super::equations::embedding_loss;
use super::preload::permitted_preload;
use super::resilience::{resilience, Resilience};
use super::CalcError;
use crate::data::{strength, thread};
use crate::model::Joint;

/// A bolting point of one fastener type.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub resilience: Resilience,
    /// Permitted assembly preload F_Mzul in N.
    pub permitted: f64,
    /// Smallest assembly preload F_Mzul / alpha_A in N.
    pub smallest: f64,
    /// Smallest preload in service F_Vmin in N: the smallest assembly
    /// preload less the loss F_Z by embedding, (R4/1). A model with contact
    /// is calculated with it (VDI 2230 Blatt 2, 7.4, R2).
    pub service: f64,
}

/// The bolting point of the fastener type `kind` of the joint.
pub fn point(joint: &Joint, kind: usize) -> Result<Point, CalcError> {
    let fastener = joint.fasteners.get(kind).ok_or(CalcError::NoBolts)?;
    let found = thread::lookup(fastener.diameter, fastener.pitch);
    let thread = found.ok_or(CalcError::UnknownThread)?;
    let proof_stress = strength::proof_stress(fastener.strength, fastener.diameter);
    let resilience = resilience(joint, fastener, &thread)?;
    let permitted = permitted_preload(fastener, &thread, proof_stress);
    let factor = fastener.tightening_factor;
    if !(permitted.is_finite() && permitted > 0.0 && factor >= 1.0) {
        return Err(CalcError::AssemblyValue);
    }
    let smallest = permitted / factor;
    let service = smallest - embedding_loss(fastener.embedding, resilience.bolt, resilience.parts);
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
