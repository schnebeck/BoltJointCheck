// BoltJointCheck - crates/bjc-core/src/calc/single/mod.rs
// Single-bolt verification of the bolting points of the joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, section 4, for bolting points
//! concentrically or eccentrically clamped and loaded, with the thermal
//! preload change of R4 at the operating temperatures (`thermal`). The
//! bolt loads F_A and F_q come from the rigid body load distribution; the
//! eccentric values of a fastener type hold for all of its bolts.
//!
//! The bolts of one fastener type are tightened alike and verified together:
//! among them the bolting point with the largest minimum assembly preload
//! governs the preload, the largest axial load governs the stresses of the
//! bolt, and slipping is checked at every bolting point. A joint with
//! several fastener types has one verification for each type in use.

pub mod bearing;
pub mod bending_body;
pub mod bolt_outer;
pub mod bolt_pieces;
pub mod checks;
pub mod eccentric;
pub mod eccentric_layout;
pub mod engagement;
pub mod equations;
pub mod equations_eccentric;
pub mod fatigue;
pub mod head_capacity;
pub mod lift_off;
pub mod point;
pub mod preload;
mod report;
mod report_bearing;
mod report_bounds;
mod report_checks;
mod report_countersunk;
mod report_eccentric;
mod report_engagement;
mod report_outer;
mod report_shear;
mod report_yielding;
pub mod resilience;
pub mod reversal;
pub mod shear;
mod span;
pub mod stack;
pub mod supplied;
pub mod supplied_preload;
mod supplied_report;
pub mod thermal;
mod usable;
pub mod yielding;

use self::checks::{Checks, Loading};
use self::eccentric::Eccentricity;
use self::preload::Preload;
use self::resilience::Resilience;
use self::supplied::{Supplied, Taken};
use self::usable::{assembly_usable, fastener_usable};
use super::rigid::{distribute, BoltLoad};
use super::{fasteners_in_use, CalcError};
use crate::data::{strength, thread};
use crate::model::Joint;

pub use self::report::tables;
pub use self::supplied_report::tables as supplied_tables;

/// Verification of the bolts of one fastener type. Indices of bolts count
/// the bolts of that type in the order of the joint.
#[derive(Debug, Clone, PartialEq)]
pub struct Verification {
    /// Index of the fastener type in the list of the joint.
    pub fastener: usize,
    /// D_A, delta_P and Phi_K of every bolt of a type whose D_A follows
    /// from the geometry; empty for a given D_A. `resilience` is then the
    /// one of the bolt with the largest axial load.
    pub outer: Vec<bolt_outer::BoltOuter>,
    pub resilience: Resilience,
    pub preload: Preload,
    pub checks: Checks,
    /// What the verification took from a model that delivers the bolt loads
    /// directly; none for the loads of the model calculation.
    pub taken: Option<Taken>,
    /// Eccentric clamping and loading; none for a concentric bolting point
    /// and for the bolt loads of a model that delivers them directly.
    pub eccentric: Option<Eccentricity>,
    /// The same verification with the free loaded thread of stress diameter
    /// d_S in place of the core diameter d_3, for information; see `span`.
    pub span: Option<Box<Verification>>,
}

/// `kind` is a fastener type of the joint; `loads` holds the loads of its
/// bolts from the model calculation. With `supplied` the bolt loads of a
/// model of class II or higher take their place (VDI 2230 Blatt 2, 7.4).
fn verify_type(
    joint: &Joint,
    kind: usize,
    loads: &[BoltLoad],
    supplied: Option<&Supplied>,
) -> Result<Verification, CalcError> {
    let mut found = verify_variant(joint, kind, loads, supplied, false)?;
    found.span = span::span(joint, kind, loads, supplied, &found);
    Ok(found)
}

/// The verification of `verify_type`; with `stress_thread` the free loaded
/// thread of the bolt has the stress diameter d_S.
fn verify_variant(
    joint: &Joint,
    kind: usize,
    loads: &[BoltLoad],
    supplied: Option<&Supplied>,
    stress_thread: bool,
) -> Result<Verification, CalcError> {
    let assembly = &joint.assembly;
    let fastener = &joint.fasteners[kind];
    if !fastener_usable(fastener, assembly.joint_kind) {
        return Err(CalcError::AssemblyValue);
    }
    let diameter = fastener.diameter;
    let thread = thread::lookup(diameter, fastener.pitch).ok_or(CalcError::UnknownThread)?;
    let proof_stress = strength::proof_stress(fastener.strength, diameter);
    let diameters = match supplied {
        None => bolt_outer::outer_diameters(joint, kind),
        Some(_) => Vec::new(),
    };
    let own = bolt_outer::resiliences(joint, fastener, &thread, stress_thread, &diameters)?;
    let axial: Vec<f64> = loads.iter().map(|load| load.axial).collect();
    let mut resilience =
        match bolt_outer::deciding(&axial, assembly.load_ratio).and_then(|index| own.get(index)) {
            Some(found) => *found,
            None => resilience::resilience_with(joint, fastener, &thread, stress_thread)?,
        };
    let eccentric = match (&fastener.eccentric, supplied) {
        (Some(values), None) => Some(eccentric::eccentric(
            joint,
            kind,
            &thread,
            &mut resilience,
            values,
        )?),
        _ => None,
    };
    let opening = eccentric.map_or_else(Default::default, |found| found.opening);
    // The model of class II or higher runs without temperatures.
    let thermal_of = |found: &Resilience| match supplied {
        None => thermal::preload_change(joint, fastener, found),
        Some(_) => thermal::Thermal::default(),
    };
    let common_of = |found: &Resilience| {
        preload::Common::new(fastener, &thread, proof_stress, found, thermal_of(found))
    };
    let common = common_of(&resilience);
    let commons: Vec<preload::Common> = own.iter().map(common_of).collect();
    let mut preload = preload::preload(
        assembly, fastener, &thread, common, &commons, loads, opening,
    );
    let mut taken = match supplied {
        Some(supplied) => Some(supplied::take(joint, &thread, supplied)?),
        None => None,
    };
    let loading = match (&mut taken, supplied) {
        (Some(taken), Some(supplied)) => {
            // The model runs at the smallest preload in service; without
            // clamp loads of the model R5 and R6 stay open (Blatt 2, 7.4,
            // R5/R6).
            preload.governing = taken.bolt;
            preload.required_min = preload.permitted / fastener.tightening_factor;
            preload.required_max = preload.permitted;
            let alpha = fastener.tightening_factor;
            taken.required = supplied.clamps.as_deref().and_then(|clamps| {
                supplied_preload::require(joint, kind, clamps, &mut preload, alpha)
            });
            taken.loading()
        }
        _ => {
            let bending = fastener.smallest_section(&thread).bending_modulus();
            let section = [thread.stress_area(), bending];
            let factor = resilience.factor_bolt;
            let ratio = assembly.load_ratio;
            Loading::of_axial(factor, &axial, ratio, section, eccentric.as_ref())
        }
    };
    // The smallest preload in service, F_Mzul / alpha_A - F_Z - Delta F_Vth
    // with a thermal gain counted as none, (R12/1).
    let additional = loading.additional;
    let beyond = yielding::yielding(fastener, &thread, proof_stress, &preload, additional);
    let smallest = yielding::smallest_preload(fastener, &mut preload, beyond.as_ref());
    let eccentric = eccentric
        .map(|found| found.with_preload(smallest, resilience.factor_clamp, assembly.load_ratio));
    let mut checks = checks::checks(joint, fastener, &thread, proof_stress, &preload, loading)?;
    // The transverse loads of a model that delivers the axial bolt loads
    // come from the rigid body model.
    let shears = match supplied {
        None => preload.demands.iter().map(|demand| demand.shear).collect(),
        Some(_) => shear::rigid_shears(joint, kind),
    };
    checks.shear = shear::shear(joint, fastener, &thread, &shears, checks.bolt_load);
    checks.yielding = beyond;
    if !assembly.has_nut() {
        let values = [resilience.clamp_length, preload.permitted];
        let found = engagement::engagement(joint, kind, &thread, values)?;
        checks.engagement = Some(found);
    }
    Ok(Verification {
        fastener: kind,
        outer: bolt_outer::summary(&diameters, &own),
        resilience,
        preload,
        checks,
        taken,
        eccentric,
        span: None,
    })
}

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
