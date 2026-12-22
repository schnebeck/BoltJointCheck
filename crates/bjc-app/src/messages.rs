// BoltJointCheck - crates/bjc-app/src/messages.rs
// Texts of the findings of the checks and of failed calculations.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::CalcError;
use bjc_core::table::{Cell, ResultTable};
use bjc_core::validate::{Issue, IssueKind};
use bjc_fem::result::Analysis;

use crate::i18n::{fill, tr};
use crate::texts::plain_number;

fn issue_key(kind: IssueKind) -> &'static str {
    match kind {
        IssueKind::NoBodies => "issue.no_bodies",
        IssueKind::SingleBody => "issue.single_body",
        IssueKind::BodySize => "issue.body_size",
        IssueKind::RingBore => "issue.ring_bore",
        IssueKind::BodyApart => "issue.body_apart",
        IssueKind::BodyMaterial => "issue.body_material",
        IssueKind::NoBolts => "issue.no_bolts",
        IssueKind::PatternCount => "issue.pattern_count",
        IssueKind::PatternSpacing => "issue.pattern_spacing",
        IssueKind::BoltDiameter => "issue.bolt_diameter",
        IssueKind::BoltOutsideBody => "issue.bolt_outside",
        IssueKind::BoltOverlap => "issue.bolt_overlap",
        IssueKind::HeadOverlap => "issue.head_overlap",
        IssueKind::FastenerMissing => "issue.fastener_missing",
        IssueKind::MixedDiameters => "issue.mixed_diameters",
        IssueKind::NoLoads => "issue.no_loads",
        IssueKind::HoleTooSmall => "issue.hole_too_small",
        IssueKind::HeadTooSmall => "issue.head_too_small",
        IssueKind::ShankTooLong => "issue.shank_too_long",
        IssueKind::ShankSections => "issue.shank_sections",
        IssueKind::ShankSectionSize => "issue.shank_section_size",
        IssueKind::ShankSectionWide => "issue.shank_section_wide",
        IssueKind::ShankSectionsLong => "issue.shank_sections_long",
        IssueKind::YieldFriction => "issue.yield_friction",
        IssueKind::YieldHardening => "issue.yield_hardening",
        IssueKind::BoreSize => "issue.bore_size",
        IssueKind::ChamferSize => "issue.chamfer_size",
        IssueKind::PlateCircle => "issue.plate_circle",
        IssueKind::PlateEccentric => "issue.plate_eccentric",
        IssueKind::RowShearLine => "issue.row_shear_line",
        IssueKind::FrictionRadius => "issue.friction_radius",
        IssueKind::LoadCycles => "issue.load_cycles",
        IssueKind::HotModulus => "issue.hot_modulus",
        IssueKind::BoltTooShort => "issue.bolt_too_short",
        IssueKind::NutPartly => "issue.nut_partly",
        IssueKind::StrengthRange => "issue.strength_range",
        IssueKind::FineThreadFatigue => "issue.fine_thread_fatigue",
        IssueKind::ShearRow => "issue.shear_row",
        IssueKind::BoltTooLong => "issue.bolt_too_long",
        IssueKind::OuterTooSmall => "issue.outer_too_small",
        IssueKind::CounterboreDepth => "issue.counterbore_depth",
        IssueKind::CounterboreDiameter => "issue.counterbore_diameter",
        IssueKind::CountersinkFitting => "issue.countersink_fitting",
        IssueKind::CountersinkMissing => "issue.countersink_missing",
        IssueKind::CountersinkSize => "issue.countersink_size",
        IssueKind::CountersinkDiameter => "issue.countersink_diameter",
        IssueKind::CountersinkDepth => "issue.countersink_depth",
        IssueKind::EccentricLoad => "issue.eccentric_load",
        IssueKind::EccentricEdge => "issue.eccentric_edge",
        IssueKind::EccentricBreadth => "issue.eccentric_breadth",
        IssueKind::EccentricInterface => "issue.eccentric_interface",
        IssueKind::EccentricLever => "issue.eccentric_lever",
        IssueKind::EccentricOpens => "issue.eccentric_opens",
        IssueKind::EccentricWidth => "issue.eccentric_width",
        IssueKind::FemBody => "issue.fem_body",
        IssueKind::FemSameBody => "issue.fem_same_body",
        IssueKind::FemPreload => "issue.fem_preload",
        IssueKind::FemOneBody => "issue.fem_one_body",
        IssueKind::HeadOverEdge => "issue.head_over_edge",
        IssueKind::NutOverEdge => "issue.nut_over_edge",
        IssueKind::FemSinkOut => "issue.fem_sink_out",
        IssueKind::FemSinkOverlap => "issue.fem_sink_overlap",
        IssueKind::FemConeOut => "issue.fem_cone_out",
        IssueKind::FemConeOverlap => "issue.fem_cone_overlap",
        IssueKind::FemHeadWidth => "issue.fem_head_width",
        IssueKind::FemNutWidth => "issue.fem_nut_width",
        IssueKind::FemBearingHole => "issue.fem_bearing_hole",
        IssueKind::FemThinBody => "issue.fem_thin_body",
        IssueKind::FemThinFloor => "issue.fem_thin_floor",
        IssueKind::FemSinkStep => "issue.fem_sink_step",
        IssueKind::FemAdjoiningSize => "issue.fem_adjoining_size",
        IssueKind::FemAdjoiningWall => "issue.fem_adjoining_wall",
        IssueKind::FemAdjoiningMiddle => "issue.fem_adjoining_middle",
        IssueKind::FemAdjoiningOutside => "issue.fem_adjoining_outside",
        IssueKind::FemAdjoiningBolt => "issue.fem_adjoining_bolt",
        IssueKind::FemFaceMissing => "issue.fem_face_missing",
        IssueKind::FemHollowSolid => "issue.fem_hollow_solid",
        IssueKind::BodyTemperature => "issue.body_temperature",
        IssueKind::BodyRelaxation => "issue.body_relaxation",
        IssueKind::HotStrengthMissing => "issue.hot_strength_missing",
        IssueKind::HotStrengthRange => "issue.hot_strength_range",
        IssueKind::HotStrengthValue => "issue.hot_strength_value",
        IssueKind::HotStrengthHigh => "issue.hot_strength_high",
        IssueKind::HotSourceMissing => "issue.hot_source_missing",
        IssueKind::WasherHotMissing => "issue.washer_hot_missing",
        IssueKind::ProofStressMissing => "issue.proof_stress_missing",
        IssueKind::ExpansionMissing => "issue.expansion_missing",
        IssueKind::BoltTemperature => "issue.bolt_temperature",
        IssueKind::BoltRelaxation => "issue.bolt_relaxation",
        IssueKind::HotProofStress => "issue.hot_proof_stress",
        IssueKind::YieldHot => "issue.yield_hot",
        IssueKind::TighteningGuide => "issue.tightening_guide",
        IssueKind::TighteningDiameter => "issue.tightening_diameter",
        IssueKind::GrooveTop => "issue.groove_top",
        IssueKind::GrooveSize => "issue.groove_size",
        IssueKind::GrooveDepth => "issue.groove_depth",
        IssueKind::GrooveOutside => "issue.groove_outside",
        IssueKind::GrooveBolt => "issue.groove_bolt",
        IssueKind::GrooveForce => "issue.groove_force",
        IssueKind::RingSize => "issue.ring_size",
        IssueKind::RingHardness => "issue.ring_hardness",
        IssueKind::RingSqueezeLow => "issue.ring_squeeze_low",
        IssueKind::RingSqueezeHigh => "issue.ring_squeeze_high",
        IssueKind::RingFill => "issue.ring_fill",
        IssueKind::RingWall => "issue.ring_wall",
        IssueKind::FrictionInterface => "issue.friction_interface",
        IssueKind::InterfaceCount => "issue.interface_count",
        IssueKind::InterfacesMissing => "issue.interfaces_missing",
        IssueKind::IntroductionTapped => "issue.introduction_tapped",
        IssueKind::LoadRatio => "issue.load_ratio",
        IssueKind::ClampLoad => "issue.clamp_load",
        IssueKind::IntroductionFactor => "issue.introduction_factor",
        IssueKind::IntroductionLengths => "issue.introduction_lengths",
        IssueKind::BoltFriction => "issue.bolt_friction",
        IssueKind::TighteningFactor => "issue.tightening_factor",
        IssueKind::Utilization => "issue.utilization",
        IssueKind::BoltElasticity => "issue.bolt_elasticity",
        IssueKind::EmbeddingAmount => "issue.embedding_amount",
        IssueKind::ShankLength => "issue.shank_length",
        IssueKind::NutBearing => "issue.nut_bearing",
        IssueKind::InterfaceBearing => "issue.interface_bearing",
        IssueKind::WasherSize => "issue.washer_size",
    }
}

/// The finding in words: "{0}" and "{1}" of the text are the names of the
/// elements, "{2}" and "{3}" the two sizes.
pub fn issue_text(issue: &Issue) -> String {
    let values = issue.values.map(plain_number);
    let names = [issue.subject.as_str(), issue.other.as_str()];
    fill(
        issue_key(issue.kind),
        &[names[0], names[1], &values[0], &values[1]],
    )
}

pub fn failure_text(error: CalcError) -> &'static str {
    match error {
        CalcError::NoBolts => tr("failure.no_bolts"),
        CalcError::NoFastener => tr("failure.no_fastener"),
        CalcError::MixedDiameters => tr("failure.mixed_diameters"),
        CalcError::MixedFasteners => tr("failure.mixed_fasteners"),
        CalcError::TiltNotCarried => tr("failure.tilt"),
        CalcError::UnknownThread => tr("failure.thread"),
        CalcError::ClampLength => tr("failure.clamp_length"),
        CalcError::BearingArea => tr("failure.bearing_area"),
        CalcError::OuterDiameter => tr("failure.outer_diameter"),
        CalcError::AssemblyValue => tr("failure.assembly_value"),
        CalcError::NotARow => tr("failure.not_a_row"),
        CalcError::LoadInsideRow => tr("failure.load_inside_row"),
        CalcError::LoadBesideRow => tr("failure.load_beside_row"),
        CalcError::BeamSection => tr("failure.beam_section"),
        CalcError::BeddingRange => tr("failure.bedding_range"),
        CalcError::BoltLength => tr("failure.bolt_length"),
        CalcError::EccentricValue => tr("failure.eccentric_value"),
        CalcError::EccentricOpens => tr("failure.eccentric_opens"),
        CalcError::ThreadTolerance => tr("failure.thread_tolerance"),
    }
}

/// The remark on the rows with the stress diameter d_S in the free thread,
/// where the tables hold such rows.
pub fn thread_span_note(tables: &[ResultTable]) -> Option<&'static str> {
    let marked = |cell: &Cell| *cell == Cell::Label("verdict.information");
    let rows = tables.iter().flat_map(|table| &table.rows);
    let found = rows.flatten().any(marked);
    found.then(|| tr("basis.thread_span"))
}

/// Share of the pairs whose change of state under the loads with d_S in
/// the free thread the notes name.
const SPAN_SHARE: f64 = 0.01;

/// The remark that the values with d_S keep the contact state of the main
/// run, where more than `SPAN_SHARE` of the pairs would change it.
pub fn span_state_note(analysis: &Analysis) -> Option<String> {
    let span = analysis.span.as_ref()?;
    let many = span.changed as f64 > SPAN_SHARE * analysis.sizes.pairs as f64;
    many.then(|| fill("fem.note_span_state", &[&span.changed.to_string()]))
}
