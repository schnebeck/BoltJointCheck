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
//! every bolting point has its own loads, load factor, loss F_Z and thermal
//! change, and each check takes the bolting point that is worst for it. A joint with
//! several fastener types has one verification for each type in use.

pub mod bearing;
pub mod bending_body;
pub mod bolt_loads;
pub mod bolt_outer;
pub mod bolt_pieces;
pub mod checks;
pub mod diagram;
pub mod eccentric;
pub mod eccentric_layout;
pub mod engagement;
mod entry;
pub mod equations;
pub mod equations_eccentric;
pub mod fatigue;
pub mod head_capacity;
pub mod lift_off;
pub mod loading;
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
mod report_parts;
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
mod supplied_shortage;
mod supplied_table;
mod supplied_take;
pub mod thermal;
pub mod tightening;
mod usable;
pub mod yielding;

use self::checks::Checks;
use self::eccentric::Eccentricity;
use self::lift_off::Lifting;
use self::loading::{Bearer, Loading};
use self::preload::Preload;
use self::resilience::Resilience;
use self::supplied::{Supplied, Taken};
use self::usable::fastener_usable;
use super::rigid::BoltLoad;
use super::CalcError;
use crate::data::{strength, thread};
use crate::model::Joint;

pub use self::entry::{verify, verify_all, verify_supplied};
pub use self::report::tables;
pub use self::supplied_report::tables as supplied_tables;

/// Verification of the bolts of one fastener type. Indices of bolts count
/// the bolts of that type in the order of the joint.
#[derive(Debug, Clone, PartialEq)]
pub struct Verification {
    /// Index of the fastener type in the list of the joint.
    pub fastener: usize,
    /// D_A, delta_P and Phi_K of every bolt of a type whose D_A follows
    /// from the geometry; empty for a given D_A. `resilience` and
    /// `eccentric` are then those of the bolt with the largest additional
    /// load.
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
    /// The bolting point closest to its opening limit; none for the loads
    /// of a model.
    pub lifting: Option<Lifting>,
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
        Some(_) => vec![bolt_outer::widest(joint, kind)],
    };
    let mut points = bolt_outer::resiliences(joint, fastener, &thread, stress_thread, &diameters)?;
    let eccentric = match (&fastener.eccentric, supplied) {
        (Some(values), None) => points
            .iter_mut()
            .map(|point| eccentric::eccentric(joint, kind, &thread, point, values))
            .collect::<Result<Vec<_>, _>>()?,
        _ => Vec::new(),
    };
    let common = |(index, found): (usize, &Resilience)| {
        let thermal = thermal::preload_change(joint, fastener, found);
        let own = eccentric.get(index);
        let opening = own.map_or_else(Default::default, |own| own.opening);
        preload::Common::new(fastener, &thread, proof_stress, found, thermal, opening)
    };
    let commons: Vec<preload::Common> = points.iter().enumerate().map(common).collect();
    let mut preload = preload::preload(assembly, fastener, &thread, &commons, loads);
    let mut taken = None;
    let loading = match supplied {
        Some(supplied) => {
            let (found, loading) =
                supplied_take::take_all(joint, kind, &thread, supplied, &mut preload)?;
            taken = Some(found);
            loading
        }
        None => {
            let axial: Vec<[f64; 2]> = loads
                .iter()
                .map(|load| [load.axial, load.axial_lower])
                .collect();
            let bearer = |bolt: usize| Bearer {
                factor: points.get(bolt).unwrap_or(&points[0]).factor_bolt,
                eccentric: eccentric.get(bolt).or(eccentric.first()),
            };
            let area = fastener.thread_section(&thread).area();
            Loading::of_axial(bearer, &axial, assembly.load_ratio, area)
        }
    };
    let additional = loading.largest_forces();
    let beyond = yielding::yielding(fastener, &thread, proof_stress, &preload, &additional);
    yielding::apply(&mut preload, &beyond);
    if let Some(supplied) = supplied {
        let factor = fastener.tightening_factor;
        let shortage = supplied_shortage::shortage(supplied, &preload, factor, &beyond);
        if !shortage.is_empty() {
            let lowered = supplied_shortage::lowered(supplied, &shortage);
            let (found, _) = supplied_take::take_all(joint, kind, &thread, &lowered, &mut preload)?;
            taken = Some(found);
        }
    }
    let lifting = match supplied {
        None => lift_off::closest(&preload, &eccentric, assembly.load_ratio),
        Some(_) => None,
    };
    let mut checks = checks::checks(joint, fastener, &thread, proof_stress, &preload, &loading)?;
    // The transverse loads of a model that delivers the axial bolt loads
    // come from the rigid body model, and from the model itself where that
    // one cannot distribute them.
    let shears = match supplied {
        None => preload.demands.iter().map(|demand| demand.shear).collect(),
        Some(supplied) => shear::rigid_shears(joint, kind)
            .or(supplied.shears.clone())
            .unwrap_or_default(),
    };
    checks.shear = shear::shear(joint, fastener, &thread, &shears, checks.bolt_load);
    checks.yielding = yielding::governing(&beyond);
    // The values that stand for the type belong to the bolt with the
    // largest additional load.
    let shown = loading::furthest(&additional, 0).map_or(0, |(bolt, _)| bolt);
    let resilience = *points.get(shown).unwrap_or(&points[0]);
    if !assembly.has_nut() {
        let values = [resilience.clamp_length, preload.permitted];
        let found = engagement::engagement(joint, kind, &thread, values)?;
        checks.engagement = Some(found);
        checks.engagement_unproven = engagement::unproven_shear(joint, kind, &thread, values);
    }
    let outer = match supplied {
        None => bolt_outer::summary(&diameters, &points),
        Some(_) => Vec::new(),
    };
    Ok(Verification {
        fastener: kind,
        outer,
        resilience,
        preload,
        checks,
        taken,
        eccentric: eccentric.get(shown).or(eccentric.first()).copied(),
        lifting,
        span: None,
    })
}
