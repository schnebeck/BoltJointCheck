// BoltJointCheck - crates/bjc-core/src/calc/single/entry.rs
// Verification of a whole joint, type by type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::supplied::Supplied;
use super::usable::assembly_usable;
use super::{verify_type, Verification};
use crate::calc::rigid::{distribute, BoltLoad};
use crate::calc::{fasteners_in_use, CalcError};
use crate::model::Joint;

/// The verification of the fastener type `kind` with the bolt loads that a
/// model delivers for its bolts.
pub fn verify_supplied(
    joint: &Joint,
    kind: usize,
    supplied: &Supplied,
) -> Result<Verification, CalcError> {
    let usable = joint.bodies.iter().all(|body| body.material.usable());
    let known = kind < joint.fasteners.len();
    if !assembly_usable(&joint.assembly) || !usable || !known {
        return Err(CalcError::AssemblyValue);
    }
    verify_type(joint, kind, &[], Some(supplied))
}

/// One verification for every fastener type in use, in the order of the types.
pub fn verify_all(joint: &Joint) -> Result<Vec<Verification>, CalcError> {
    let kinds = fasteners_in_use(joint)?;
    let (_, loads) = distribute(joint)?;
    let usable = joint.bodies.iter().all(|body| body.material.usable());
    if !assembly_usable(&joint.assembly) || !usable {
        return Err(CalcError::AssemblyValue);
    }
    let bolts = joint.bolts();
    let loads_of = |kind: usize| -> Vec<BoltLoad> {
        let of_kind = bolts
            .iter()
            .zip(&loads)
            .filter(|(bolt, _)| bolt.fastener == kind);
        of_kind.map(|(_, load)| *load).collect()
    };
    kinds
        .into_iter()
        .map(|kind| verify_type(joint, kind, &loads_of(kind), None))
        .collect()
}

/// The verification of the first fastener type in use; for a joint with one
/// type that is the whole verification.
pub fn verify(joint: &Joint) -> Result<Verification, CalcError> {
    let found = verify_all(joint)?;
    found.into_iter().next().ok_or(CalcError::NoBolts)
}
