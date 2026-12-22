// BoltJointCheck - crates/bjc-core/src/validate/mod.rs
// Plausibility checks of the input before any calculation runs.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod adjoining;
mod bodies;
mod bolts;
mod countersunk;
mod eccentric;
mod fasteners;
mod fem;
pub mod fem_shape;
mod groove;
mod hot_body;
mod kinds;
mod oring;
mod plate;
mod temperature;
mod tightening;
mod values;

use crate::model::Joint;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Blocks the calculation.
    Error,
    /// Calculation runs, the result needs attention.
    Warning,
}

/// Input table that a finding belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Bodies,
    Bolts,
    /// The values of the whole joint: friction, interfaces, load ratio.
    Assembly,
    Loads,
    /// Clamp load and load introduction.
    Loading,
    Fasteners,
    Fem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueKind {
    NoBodies,
    SingleBody,
    BodySize,
    /// Values: outer diameter, bore diameter.
    RingBore,
    /// The outline does not reach over the body below it.
    BodyApart,
    BodyMaterial,
    NoBolts,
    PatternCount,
    PatternSpacing,
    BoltDiameter,
    /// Values: distance of the axis from the edge, half hole diameter.
    BoltOutsideBody,
    /// Values: distance of the axes, hole diameter.
    BoltOverlap,
    /// Values: distance of the axes, bearing diameter of the head.
    HeadOverlap,
    /// The pattern names a fastener type that the joint does not hold.
    FastenerMissing,
    /// The types in use differ in the nominal diameter; the load
    /// distribution of the rigid body model holds for one diameter.
    MixedDiameters,
    NoLoads,
    /// Values: hole diameter, thread diameter.
    HoleTooSmall,
    /// Values: bearing diameter, hole diameter.
    HeadTooSmall,
    /// Values: shank length, clamp length.
    ShankTooLong,
    /// Values: number of listed shank sections, their largest number.
    ShankSections,
    /// Values: length and diameter of a shank section, one of them not
    /// positive.
    ShankSectionSize,
    /// Values: diameter of a shank section, hole diameter.
    ShankSectionWide,
    /// Values: length of the listed shank sections, shank length l_1.
    ShankSectionsLong,
    /// Values: largest coefficient of friction in the thread mu_Gmax, the
    /// smallest one mu_Gmin.
    YieldFriction,
    /// Values: hardening coefficient k_v, its largest value.
    YieldHardening,
    /// Values: bore d_b of a hollow bolt, the smallest diameter of the bolt.
    BoreSize,
    /// Subject: the load. Internal pressure on a circular plate, but the
    /// bolts do not stand on one circle.
    PlateCircle,
    /// Subject: the load. Internal pressure on a circular plate together
    /// with an eccentric fastener type.
    PlateEccentric,
    /// Uneven transverse forces along a bolt row are asked for, but the
    /// bolts do not lie on one line.
    RowShearLine,
    /// Values: chamfer d_ha at the hole, bearing diameter d_W of the head.
    ChamferSize,
    /// Values: own friction radius r_a, zero.
    FrictionRadius,
    /// Values: number of load cycles N_Z, the fewest of finite life.
    LoadCycles,
    /// Subject: the fastener type or the body. Values: own modulus at the
    /// operating temperature, zero.
    HotModulus,
    /// Values: bolt length, clamp length.
    BoltTooShort,
    /// The thread does not fill the nut. Values: bolt length, the length
    /// that clamp length and nut height ask for.
    NutPartly,
    /// Values: length below the interface, thickness of the tapped body.
    BoltTooLong,
    /// The strengths of the class are not stated for a bolt this large.
    /// Values: nominal diameter, largest diameter of the class.
    StrengthRange,
    /// A bolt of high strength with fine thread under alternating load.
    /// Values: pitch, pitch of the coarse thread.
    FineThreadFatigue,
    /// Values: number of bolts in the row, their pitch.
    ShearRow,
    /// Values: outside diameter D_A, hole diameter.
    OuterTooSmall,
    /// Values: depth, thickness of the uppermost body.
    CounterboreDepth,
    /// Values: diameter of the counterbore, bearing diameter of the head.
    CounterboreDiameter,
    /// A countersunk head takes no counterbore and no washer.
    CountersinkFitting,
    /// A countersunk head without the sizes of head and countersink.
    CountersinkMissing,
    /// Values: smallest actual head diameter, inner diameter of the bearing ring.
    CountersinkSize,
    /// Values: diameter of the countersink, smallest actual head diameter.
    CountersinkDiameter,
    /// Values: depth of the cone, thickness of the uppermost body.
    CountersinkDepth,
    /// The distance of the load from the bolt axis is neither given nor
    /// found in the joint, or negative. Values: the distance.
    EccentricLoad,
    /// An edge of the interface is missing or cuts the hole. Values: the
    /// edge distance, half the hole diameter.
    EccentricEdge,
    /// The breadth of the interface is missing or not positive. Values:
    /// the breadth.
    EccentricBreadth,
    /// A given bearing area or moment of inertia is not positive.
    EccentricInterface,
    /// The given values give no distance a >= 0 or no bearing area.
    EccentricLever,
    /// The clamping alone opens the interface. Values: s_sym, c_T.
    EccentricOpens,
    /// Values: width c_T of the interface, limit G or G'.
    EccentricWidth,
    /// Values: number of the named body, number of bodies.
    FemBody,
    /// The held face and the face of the loads lie on the same body.
    FemSameBody,
    /// Values: preload.
    FemPreload,
    /// The joint has one body and therefore no interface.
    FemOneBody,
    /// Values: overhang of the head bearing over the edge, bearing diameter.
    HeadOverEdge,
    /// Values: overhang of the nut bearing over the edge, bearing diameter.
    NutOverEdge,
    /// Values: length by which the counterbore passes the edge of the
    /// body, diameter of the counterbore.
    FemSinkOut,
    /// Values: length by which a counterbore reaches into the opening of
    /// another bolt, diameter of the counterbore.
    FemSinkOverlap,
    /// Values: length by which the zone that the mesh fits to the cone of
    /// a countersink passes the edge of the body, diameter of the zone.
    FemConeOut,
    /// Values: length by which that zone reaches into the opening of
    /// another bolt, diameter of the zone.
    FemConeOverlap,
    /// Values: bearing diameter of the head, diameter needed.
    FemHeadWidth,
    /// Values: bearing diameter of the nut, diameter needed.
    FemNutWidth,
    /// The bearing of one bolt reaches into the hole of another. Values:
    /// distance of the axes, distance needed.
    FemBearingHole,
    /// Values: thickness of the body, thickness needed.
    FemThinBody,
    /// Values: depth of the counterbore or height of the floor below it,
    /// whichever is lower, and the height needed.
    FemThinFloor,
    /// Subject and other: two fastener types. Values: difference of the
    /// depths of their counterbores, difference needed.
    FemSinkStep,
    /// Subject: the body. A size or the height of its structure is not
    /// positive.
    FemAdjoiningSize,
    /// Values: wall thickness, half the smaller extent of the structure.
    FemAdjoiningWall,
    /// Subject: a body between two others, which has no outer face.
    FemAdjoiningMiddle,
    /// Values: length by which the structure passes the outline of its
    /// body or covers its bore, size of the structure.
    FemAdjoiningOutside,
    /// Subject: the body, other: the bolt. Values: length by which the hole
    /// or the bearing ring reaches into the structure, its diameter.
    FemAdjoiningBolt,
    /// Subject: the body. The face named for the support or the loads
    /// belongs to a structure the body does not have.
    FemFaceMissing,
    /// Subject: the fastener type. The solid bolt of the finite element
    /// calculation has no bore. Values: bore d_b, zero.
    FemHollowSolid,
    /// Subject: the body. A groove in the last body has no interface above.
    GrooveTop,
    /// Subject: the body. Values: width and diameter of the groove.
    GrooveSize,
    /// Subject: the body. Values: depth of the groove, thickness of the body.
    GrooveDepth,
    /// Subject: the body. Values: length by which the groove passes an
    /// outline or reaches into a bore, its diameter.
    GrooveOutside,
    /// Subject: the body, other: the bolt. Values: length by which the
    /// hole reaches into the groove, the hole diameter.
    GrooveBolt,
    /// The O-ring force of a groove is negative or not a number; values:
    /// the force.
    GrooveForce,
    /// Subject: the body. The size code of the O-ring is not in DIN ISO
    /// 3601-2, Table 7. Values: the code.
    RingSize,
    /// Subject: the body. Values: hardness in Shore A, lowest hardness.
    RingHardness,
    /// Subject: the body. Values: installed squeeze in %, its least value.
    RingSqueezeLow,
    /// Subject: the body. Values: installed squeeze in %, its largest value.
    RingSqueezeHigh,
    /// Subject: the body. Values: fill of the groove in %, its largest value.
    RingFill,
    /// Subject: the body. Values: diameter of the wall the ring rests at,
    /// that diameter in DIN ISO 3601-2, Table 7.
    RingWall,
    /// Subject: the body. Values: operating temperature, the lowest one
    /// without this finding.
    BodyTemperature,
    /// Subject: the body. The preload drops with time by creep of the body.
    /// Values: operating temperature, the temperature from which it counts.
    BodyRelaxation,
    /// Subject: the body. A check in service reads a strength that is not
    /// known at the operating temperature. Values: operating temperature,
    /// the highest one at which the strengths of room temperature hold.
    HotStrengthMissing,
    /// Subject: the body. Values: operating temperature, the highest one at
    /// which the stated strengths hold.
    HotStrengthRange,
    /// Subject: the body. Values: a stated strength that is not positive,
    /// zero.
    HotStrengthValue,
    /// Subject: the body. Values: a stated strength in the heat, the lower
    /// one at room temperature.
    HotStrengthHigh,
    /// Subject: the body. Strengths in the heat are stated without a source.
    HotSourceMissing,
    /// Subject: the fastener type. The limiting pressure of a washer is not
    /// known at the operating temperature. Values: that temperature, the
    /// highest one at which the value of room temperature holds.
    WasherHotMissing,
    /// The material of the body has no 0.2 % proof stress.
    ProofStressMissing,
    /// The material of a body away from room temperature has no expansion
    /// coefficient.
    ExpansionMissing,
    /// Subject: the fastener type. The bolt runs colder than its standard
    /// allows, or no strength is known at its temperature. Values:
    /// operating temperature, the limit it passes.
    BoltTemperature,
    /// Subject: the fastener type. The preload drops with time. Values:
    /// operating temperature, the temperature from which it counts.
    BoltRelaxation,
    /// Subject: the fastener type. Values: own proof stress at the
    /// operating temperature, zero.
    HotProofStress,
    /// Subject: the fastener type. A bolt tightened to its yield point loses
    /// strength in service. Values: proof stress in service and at room
    /// temperature.
    YieldHot,
    /// Subject: the fastener type. Values: tightening factor, the lowest
    /// guide value of the chosen method.
    TighteningGuide,
    /// Subject: the fastener type. Values: nominal diameter, the smallest
    /// one the chosen method is made for.
    TighteningDiameter,
    /// Values: smallest coefficient of friction in the interface, zero.
    FrictionInterface,
    /// Values: number q_F of force-transmitting interfaces, one.
    InterfaceCount,
    /// q_F is no whole number or larger than the number of interfaces.
    /// Values: q_F, number of interfaces between the bodies.
    InterfacesMissing,
    /// Values: ratio of the lower to the upper axial load, one.
    LoadRatio,
    /// Values: required clamp load F_KP, zero.
    ClampLoad,
    /// Values: given load introduction factor n, one.
    IntroductionFactor,
    /// Values: distance a_k and length l_A of the load introduction.
    IntroductionLengths,
    /// A tapped thread joint has a joint type of Table 2 that belongs to
    /// through-bolt joints.
    IntroductionTapped,
    /// Subject: the fastener type. Values: smallest coefficients of
    /// friction in the thread and under the head.
    BoltFriction,
    /// Subject: the fastener type. Values: tightening factor, one.
    TighteningFactor,
    /// Subject: the fastener type. Values: utilization of the yield
    /// point, zero.
    Utilization,
    /// Subject: the fastener type. Values: Young's modulus and expansion
    /// coefficient of the bolt.
    BoltElasticity,
    /// Subject: the fastener type. Values: amount of embedding in
    /// micrometres, zero.
    EmbeddingAmount,
    /// Subject: the fastener type. Values: shank length l_1, zero.
    ShankLength,
    /// Subject: the fastener type. Values: bearing diameter of the nut,
    /// hole diameter.
    NutBearing,
    /// Subject: the fastener type. Values: bearing diameter D_St in the
    /// interface, hole diameter.
    InterfaceBearing,
    /// Subject: the fastener type. A washer lacks a size, its limiting
    /// pressure or its modulus. Values: its hole and outside diameter.
    WasherSize,
}

/// One finding. `subject` and `other` carry the names of the elements
/// involved, `values` the two sizes that contradict each other.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub kind: IssueKind,
    pub subject: String,
    pub other: String,
    pub values: [f64; 2],
}

impl Issue {
    pub(crate) fn new(kind: IssueKind, subject: &str, other: &str) -> Issue {
        Issue {
            kind,
            subject: subject.to_string(),
            other: other.to_string(),
            values: [0.0, 0.0],
        }
    }

    pub(crate) fn with(mut self, values: [f64; 2]) -> Issue {
        self.values = values;
        self
    }
}

pub fn has_errors(issues: &[Issue]) -> bool {
    issues
        .iter()
        .any(|issue| issue.kind.severity() == Severity::Error)
}

/// True if a finding holds the finite element run back.
pub fn blocks_fem(issues: &[Issue]) -> bool {
    let of_fem = |issue: &Issue| issue.kind.section() == Section::Fem;
    has_errors(issues) || issues.iter().any(of_fem)
}

pub fn validate(joint: &Joint) -> Vec<Issue> {
    let mut issues = Vec::new();
    bodies::check(joint, &mut issues);
    bolts::check(joint, &mut issues);
    if joint.loads.is_empty() {
        issues.push(Issue::new(IssueKind::NoLoads, "", ""));
    }
    fasteners::check(joint, &mut issues);
    values::check(joint, &mut issues);
    fem::check(joint, &mut issues);
    fem_shape::check(joint, &mut issues);
    adjoining::check(joint, &mut issues);
    groove::check(joint, &mut issues);
    temperature::check(joint, &mut issues);
    hot_body::check(joint, &mut issues);
    tightening::check(joint, &mut issues);
    plate::check(joint, &mut issues);
    issues
}
