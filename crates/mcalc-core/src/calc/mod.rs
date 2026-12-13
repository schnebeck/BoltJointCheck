// MCalc - crates/mcalc-core/src/calc/mod.rs
// Registry of the calculations that run on a confirmed joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod bedded;
pub mod bedded_fit;
mod bedded_report;
pub mod bedded_row;
pub mod rigid;
mod rigid_report;
pub mod single;

use serde::{Deserialize, Serialize};

use crate::model::Joint;
use crate::table::ResultTable;

/// Reason why a calculation has no result for the given joint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcError {
    NoBolts,
    /// A bolt pattern names a fastener type that the joint does not hold.
    NoFastener,
    /// The bolts have different nominal diameters.
    MixedDiameters,
    /// The bolts of the row belong to more than one fastener type.
    MixedFasteners,
    /// The bolt pattern has no lever arm against the torsional moment.
    TorsionNotCarried,
    /// The bolt pattern has no lever arm against the tilting moment.
    TiltNotCarried,
    /// Diameter and pitch are no thread of the tables.
    UnknownThread,
    /// No clamp length, or the shank is longer than the clamp length.
    ClampLength,
    /// The head bearing diameter does not exceed the hole diameter.
    BearingArea,
    /// The substitutional outside diameters give no deformation body.
    OuterDiameter,
    /// A material, friction or tightening value is outside its range.
    AssemblyValue,
    /// The bolts do not lie on one line at equal pitch.
    NotARow,
    /// A load acts between the ends of the bolt row.
    LoadInsideRow,
    /// The loads turn the beam about the bolt row.
    LoadBesideRow,
    /// The body above the interface is no rectangle along the bolt row.
    BeamSection,
    /// The bedding height gives no usable length ratio.
    BeddingRange,
    /// The bolt of a tapped thread joint ends inside the clamp length.
    BoltLength,
    /// A value of the eccentric bolting point is missing or out of range.
    EccentricValue,
    /// The eccentric clamping opens the interface without working load.
    EccentricOpens,
    /// The standard gives no tolerance of grade 6 for the thread.
    ThreadTolerance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalcKind {
    /// Bolt loads by rigid body mechanics, VDI 2230 Blatt 2, section 6.3.1.
    RigidBody,
    /// Single-bolt verification, VDI 2230 Blatt 1, section 4.
    SingleBolt,
    /// Bolt row as elastically bedded beam, VDI 2230 Blatt 2, section 6.4.5.
    BeddedBeam,
}

impl CalcKind {
    pub const ALL: [CalcKind; 3] = [
        CalcKind::RigidBody,
        CalcKind::SingleBolt,
        CalcKind::BeddedBeam,
    ];

    /// Name of the calculation in the localization file.
    pub fn key(self) -> &'static str {
        match self {
            CalcKind::RigidBody => "calc.rigid",
            CalcKind::SingleBolt => "calc.single",
            CalcKind::BeddedBeam => "calc.bedded",
        }
    }

    /// Text in the localization file that states the model and its limits.
    pub fn basis_key(self) -> &'static str {
        match self {
            CalcKind::RigidBody => "basis.rigid",
            CalcKind::SingleBolt => "basis.single",
            CalcKind::BeddedBeam => "basis.bedded",
        }
    }

    pub fn run(self, joint: &Joint) -> Result<Vec<ResultTable>, CalcError> {
        match self {
            CalcKind::RigidBody => rigid_report::tables(joint),
            CalcKind::SingleBolt => single::tables(joint),
            CalcKind::BeddedBeam => bedded_report::tables(joint),
        }
    }
}

/// The fastener types that the bolt patterns use, ascending.
pub(crate) fn fasteners_in_use(joint: &Joint) -> Result<Vec<usize>, CalcError> {
    let known = |index: usize| index < joint.fasteners.len();
    if !joint.patterns.iter().all(|pattern| known(pattern.fastener)) {
        return Err(CalcError::NoFastener);
    }
    Ok(joint.used_fasteners())
}
