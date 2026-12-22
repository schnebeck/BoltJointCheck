// BoltJointCheck - crates/bjc-core/src/validate/kinds.rs
// Severity and input section of every kind of finding.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{IssueKind, Section, Severity};

impl IssueKind {
    pub fn severity(self) -> Severity {
        match self {
            IssueKind::SingleBody
            | IssueKind::NoLoads
            | IssueKind::HeadOverlap
            | IssueKind::MixedDiameters
            | IssueKind::BoltTooLong
            | IssueKind::NutPartly
            | IssueKind::StrengthRange
            | IssueKind::FineThreadFatigue
            | IssueKind::FemBody
            | IssueKind::FemSameBody
            | IssueKind::FemPreload
            | IssueKind::FemOneBody
            | IssueKind::HeadOverEdge
            | IssueKind::NutOverEdge
            | IssueKind::FemSinkOut
            | IssueKind::FemSinkOverlap
            | IssueKind::FemConeOut
            | IssueKind::FemConeOverlap
            | IssueKind::FemHeadWidth
            | IssueKind::FemNutWidth
            | IssueKind::FemBearingHole
            | IssueKind::FemThinBody
            | IssueKind::FemThinFloor
            | IssueKind::FemSinkStep
            | IssueKind::FemAdjoiningSize
            | IssueKind::FemAdjoiningWall
            | IssueKind::FemAdjoiningMiddle
            | IssueKind::FemAdjoiningOutside
            | IssueKind::FemAdjoiningBolt
            | IssueKind::FemFaceMissing
            | IssueKind::FemHollowSolid
            | IssueKind::EccentricWidth
            | IssueKind::RingSqueezeLow
            | IssueKind::RingSqueezeHigh
            | IssueKind::RingFill
            | IssueKind::RingWall
            | IssueKind::BodyTemperature
            | IssueKind::BodyRelaxation
            | IssueKind::HotStrengthMissing
            | IssueKind::HotStrengthRange
            | IssueKind::HotStrengthHigh
            | IssueKind::HotSourceMissing
            | IssueKind::WasherHotMissing
            | IssueKind::ProofStressMissing
            | IssueKind::ExpansionMissing
            | IssueKind::BoltTemperature
            | IssueKind::BoltRelaxation
            | IssueKind::YieldHot
            | IssueKind::TighteningGuide
            | IssueKind::TighteningDiameter
            | IssueKind::PlateCircle
            | IssueKind::PlateEccentric
            | IssueKind::RowShearLine => Severity::Warning,
            _ => Severity::Error,
        }
    }

    pub fn section(self) -> Section {
        match self {
            IssueKind::NoBodies
            | IssueKind::SingleBody
            | IssueKind::BodySize
            | IssueKind::RingBore
            | IssueKind::BodyApart
            | IssueKind::BodyMaterial
            | IssueKind::GrooveTop
            | IssueKind::GrooveSize
            | IssueKind::GrooveDepth
            | IssueKind::GrooveOutside
            | IssueKind::GrooveBolt
            | IssueKind::GrooveForce
            | IssueKind::RingSize
            | IssueKind::RingHardness
            | IssueKind::RingSqueezeLow
            | IssueKind::RingSqueezeHigh
            | IssueKind::RingFill
            | IssueKind::RingWall
            | IssueKind::BodyTemperature
            | IssueKind::BodyRelaxation
            | IssueKind::HotStrengthMissing
            | IssueKind::HotStrengthRange
            | IssueKind::HotStrengthValue
            | IssueKind::HotStrengthHigh
            | IssueKind::HotSourceMissing
            | IssueKind::ProofStressMissing
            | IssueKind::ExpansionMissing => Section::Bodies,
            IssueKind::NoBolts
            | IssueKind::PatternCount
            | IssueKind::PatternSpacing
            | IssueKind::FastenerMissing
            | IssueKind::BoltOutsideBody
            | IssueKind::BoltOverlap
            | IssueKind::HeadOverlap
            | IssueKind::HeadOverEdge
            | IssueKind::NutOverEdge
            | IssueKind::MixedDiameters => Section::Bolts,
            IssueKind::NoLoads
            | IssueKind::PlateCircle
            | IssueKind::PlateEccentric
            | IssueKind::RowShearLine => Section::Loads,
            IssueKind::FrictionInterface
            | IssueKind::InterfaceCount
            | IssueKind::InterfacesMissing
            | IssueKind::LoadRatio => Section::Assembly,
            IssueKind::ClampLoad
            | IssueKind::IntroductionFactor
            | IssueKind::IntroductionLengths
            | IssueKind::IntroductionTapped => Section::Loading,
            IssueKind::FemBody
            | IssueKind::FemSameBody
            | IssueKind::FemPreload
            | IssueKind::FemOneBody
            | IssueKind::FemSinkOut
            | IssueKind::FemSinkOverlap
            | IssueKind::FemConeOut
            | IssueKind::FemConeOverlap
            | IssueKind::FemHeadWidth
            | IssueKind::FemNutWidth
            | IssueKind::FemBearingHole
            | IssueKind::FemThinBody
            | IssueKind::FemThinFloor
            | IssueKind::FemSinkStep
            | IssueKind::FemAdjoiningSize
            | IssueKind::FemAdjoiningWall
            | IssueKind::FemAdjoiningMiddle
            | IssueKind::FemAdjoiningOutside
            | IssueKind::FemAdjoiningBolt
            | IssueKind::FemFaceMissing
            | IssueKind::FemHollowSolid => Section::Fem,
            _ => Section::Fasteners,
        }
    }
}
