// BoltJointCheck - crates/bjc-core/src/calc/single/bolt_outer.rs
// Resilience of every bolt of a type with its own outside diameter D_A.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.1.2.1.
//!
//! A fastener type whose D_A follows from the geometry gives every bolt
//! the D_A of `outer_diameter`: twice the mean edge distance in the
//! interface, at most up to the edge of the neighbouring holes. Each bolt
//! then has its own delta_P, Phi, embedding loss F_Z and thermal preload
//! change, and so its own required preload and residual clamp load.

use super::resilience::{resilience_with, Resilience};
use crate::calc::CalcError;
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::model::Joint;
use crate::outer_diameter::derived_outer_diameters;

/// D_A of one bolt and what follows from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltOuter {
    /// Index of the bolt among the bolts of its type.
    pub bolt: usize,
    /// Outside diameter D_A from the geometry.
    pub diameter: f64,
    /// Resilience delta_P of the clamped parts in mm/N.
    pub parts: f64,
    /// Load factor Phi_K, Eq. (80).
    pub load_factor: f64,
}

/// D_A of the bolts of the type `kind` in the order of their loads; empty
/// when the type takes its given D_A.
pub fn outer_diameters(joint: &Joint, kind: usize) -> Vec<f64> {
    let fastener = &joint.fasteners[kind];
    if !fastener.outer_derived {
        return Vec::new();
    }
    let bolts = joint.bolts();
    let derived = derived_outer_diameters(joint);
    let of_kind = bolts
        .iter()
        .zip(derived)
        .filter(|(bolt, _)| bolt.fastener == kind);
    let own = |(_, diameter): (_, Option<f64>)| diameter.unwrap_or(fastener.outer_diameter);
    of_kind.map(own).collect()
}

/// Resiliences of the bolts with the outside diameters `diameters`; one
/// that holds for every bolt where there are none.
pub fn resiliences(
    joint: &Joint,
    fastener: &Fastener,
    thread: &Thread,
    stress_thread: bool,
    diameters: &[f64],
) -> Result<Vec<Resilience>, CalcError> {
    let with = |diameter: &f64| {
        let mut own = fastener.clone();
        own.outer_diameter = *diameter;
        resilience_with(joint, &own, thread, stress_thread)
    };
    if diameters.is_empty() {
        return Ok(vec![with(&fastener.outer_diameter)?]);
    }
    diameters.iter().map(with).collect()
}

/// The outside diameter that stands for all bolts of the type `kind` where
/// no axial loads tell them apart: the given one, or the largest one from
/// the geometry, whose stiff parts lose the most preload by embedding.
pub fn widest(joint: &Joint, kind: usize) -> f64 {
    let own = outer_diameters(joint, kind).into_iter();
    own.reduce(f64::max)
        .unwrap_or(joint.fasteners[kind].outer_diameter)
}

/// The values of every bolt for the report.
pub fn summary(diameters: &[f64], resiliences: &[Resilience]) -> Vec<BoltOuter> {
    let pairs = diameters.iter().zip(resiliences).enumerate();
    let entry = |(bolt, (diameter, resilience)): (usize, (&f64, &Resilience))| BoltOuter {
        bolt,
        diameter: *diameter,
        parts: resilience.parts,
        load_factor: resilience.load_factor,
    };
    pairs.map(entry).collect()
}
