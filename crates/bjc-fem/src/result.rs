// BoltJointCheck - crates/bjc-fem/src/result.rs
// Result of the finite element calculation of a joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::fem_bolts::BoltMode;
use crate::mesh::CutRing;

/// One bolt under the working loads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoltResult {
    pub name: String,
    /// Index of the fastener type.
    pub fastener: usize,
    /// Preload before the working loads in N.
    pub preload: f64,
    /// Bolt force under the working loads in N.
    pub force: f64,
    /// Additional bolt force F_SA in N.
    pub added: f64,
    /// Additional bending moment M_SA = M_S - M_V in N mm, the largest
    /// along the bolt (VDI 2230 Blatt 2:2014-12, 7.3.3.2). The moment runs
    /// linearly between the bearing planes, so the largest value lies at
    /// one of them.
    pub bending: f64,
    /// Additional bending moment at mid clamp length in N mm: the relative
    /// tilt of the two bearings over the bending resilience beta_S, Blatt 2,
    /// Eq. (89), which Blatt 1, Eq. (185), describes.
    pub bending_mid: f64,
    /// Largest bending moment along the bolt under the preload alone M_V in
    /// N mm: the bolt is in place while it is tightened and bends with the
    /// tilt of its bearings (Blatt 2:2014-12, 7.2.2.2).
    pub bending_preload: f64,
    /// Additional transverse force in the bolt in N.
    pub shear: f64,
    /// Residual clamp force F_KR at the bolt under the working loads in N;
    /// see `bolt_clamp`.
    pub residual_clamp: f64,
    /// Change of the plate force F_PA at the bolt in N.
    pub plate_relief: f64,
    /// Transverse force the interface carries at the bolt in N; see
    /// `bolt_clamp`.
    pub interface_shear: f64,
    /// Size of the torque about the bolt axis that the interface carries
    /// at the bolt in N mm; see `bolt_clamp`.
    pub interface_torque: f64,
    /// Additional torque about its axis that the bolt carries in N mm.
    pub torsion: f64,
    /// Clamp force F_KQ against slipping at the bolt in N and the safety
    /// against slipping S_G = F_KR / F_KQ there; see `slip_safety`.
    pub slip: SlipAt,
}

/// Slipping at one bolt, at the interface where it is closest.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SlipAt {
    /// Clamp force that would just hold the loads at the bolt by friction,
    /// F_KQ in N; zero without a transverse load, infinite where the
    /// interface has no friction left at the bolt.
    pub friction_clamp: f64,
    /// Residual clamp force F_KR at that interface in N.
    pub residual: f64,
    /// S_G = F_KR / F_KQ; infinite without a transverse load, zero where
    /// the interface is open at the bolt.
    pub safety: f64,
}

impl SlipAt {
    /// No value, where the model gives no clamp force at the bolt.
    pub const UNKNOWN: SlipAt = SlipAt {
        friction_clamp: f64::NAN,
        residual: f64::NAN,
        safety: f64::NAN,
    };
}

/// One interface under the working loads.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InterfaceResult {
    /// Indices of the bodies below and above.
    pub bodies: [usize; 2],
    /// Sum of the pressure over the closed area in N.
    pub clamp: f64,
    /// Share of the interface area that is open.
    pub open_share: f64,
    /// Share of the interface area that is closed under the preload alone
    /// and open under the loads. Area that the loads close elsewhere does
    /// not count against it.
    pub opened_share: f64,
    /// Largest pressure in N/mm^2.
    pub pressure_max: f64,
    /// Size of the sum of the shear forces in the plane of the interface in N.
    pub friction_force: f64,
    /// Same values under the preload alone.
    pub clamp_preload: f64,
    pub open_share_preload: f64,
}

/// How the closed parts of the interfaces took shear in the result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sliding {
    /// Coulomb's law: closed parts slide beyond friction times pressure.
    Followed,
    /// Closed parts stick, as the calculation was asked to.
    Sticking,
    /// The sliding state did not settle; closed parts stick in this result.
    Unsettled,
}

/// Where the preload of a fastener type comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreloadSource {
    /// Smallest preload in service F_Vmin of the fastener type.
    Smallest,
    /// The value given with the settings of the calculation.
    Given,
}

/// One fastener type in the model.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TypeResult {
    pub fastener: usize,
    pub preload: f64,
    pub source: PreloadSource,
    /// Resilience of the bolt in the model in mm/N.
    pub bolt_model: f64,
    /// Resilience delta_S of VDI 2230 Blatt 1 in mm/N.
    pub bolt_guideline: f64,
    /// Approach of the two bearing rings of the first bolt of the type per
    /// preload, while all bolts are preloaded, in mm/N.
    pub parts_model: f64,
    /// Resilience delta_P of VDI 2230 Blatt 1 in mm/N.
    pub parts_guideline: f64,
}

/// Sizes and times of the calculation.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Sizes {
    pub nodes: usize,
    pub elements: usize,
    pub unknowns: usize,
    /// Entries in the lower triangle of the element matrix.
    pub entries: usize,
    pub pairs: usize,
    /// Rounds of the contact iteration under preload and under load.
    pub rounds: [usize; 2],
    /// Pairs at the edge of the closed area that were left open because
    /// they changed with every round, under preload, under load and under
    /// the lower loads.
    pub undecided: [usize; 3],
    /// The rounds ended on steady results while edge pairs still changed,
    /// under preload, under load and under the lower loads.
    pub steady: [bool; 3],
    /// Relative tolerance of steady results; zero when the rounds end only
    /// on an unchanged state.
    pub steady_tolerance: f64,
    pub mesh_seconds: f64,
    /// Numbering, assembly of the element matrix and the pattern of the
    /// equations with the contact and beam entries.
    pub assemble_seconds: f64,
    /// Factorisations of all contact rounds, a part of the rounds.
    pub factor_seconds: f64,
    pub total_seconds: f64,
    /// Threads of the pool the calculation ran on.
    pub threads: usize,
    /// The mesher fell back to a coarser mesh.
    pub coarsened: bool,
    /// The mesh lacks the fine bearing rings under head and nut.
    pub plain_rings: bool,
    /// The node ceiling of the level if the mesh stays above it.
    pub above: Option<usize>,
    /// Largest distance in mm by which the mesher moved an outline, a bore,
    /// a hole or a counterbore onto a loop it ran close to or away from it.
    pub welded: f64,
    /// The fewest node pairs of one interface around one bolt (see
    /// `pair_count`).
    pub pairs_per_bolt: usize,
    /// The coarse level meshed again with a finer grade, since a bolt had
    /// too few interface pairs (see `mesh_refine`).
    pub refined: bool,
}

/// Results under the lower working loads (VDI 2230 Blatt 2:2014-12,
/// Eq. (93)).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LowerLoads {
    /// The bolts in the order of the joint, with F_SAu and M_SAu.
    pub bolts: Vec<BoltResult>,
    pub interfaces: Vec<InterfaceResult>,
}

/// Forces of a countersunk head on the cone of its countersink in N.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Wedge {
    /// Force along the bolt axis, into the plate.
    pub axial: f64,
    /// Sum of the radial forces outward over the cone: the wedge force
    /// that spreads the countersink.
    pub radial: f64,
}

/// The whole result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Analysis {
    pub mode: BoltMode,
    pub sliding: Sliding,
    /// Coefficient of friction of the interfaces.
    pub friction: f64,
    pub bolts: Vec<BoltResult>,
    pub interfaces: Vec<InterfaceResult>,
    pub types: Vec<TypeResult>,
    /// Bearing rings whose meshed area differs from the ring of the input.
    pub rings: Vec<CutRing>,
    pub sizes: Sizes,
    /// F_SA and M_SA with the stress diameter d_S in the free thread, for
    /// the bolt models that take the core diameter d_3 there.
    pub span: Option<crate::thread_span::ThreadSpan>,
    /// F_SAu and M_SAu of every bolt under the lower working loads, the
    /// loads times the load ratio; none for a load ratio of zero.
    pub lower: Option<LowerLoads>,
    /// Forces of every countersunk head on its cone under the preload, in
    /// the order of the bolts; none for other heads.
    pub wedges: Vec<Option<Wedge>>,
    /// Equilibrium at a cut through the interfaces; none for a joint that
    /// is pulled at its bolt ends.
    pub balance: Option<crate::balance::Balance>,
    /// The O-ring of every groove with a ring force.
    pub seals: Vec<SealResult>,
    /// Outer surface of the mesh with displacements and stresses.
    pub surface: crate::surface::Surface,
}

/// O-ring force and squeeze of one groove under preload and under load.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SealResult {
    /// Index of the body with the groove.
    pub body: usize,
    /// Force of the ring along the whole groove in N.
    pub force: [f64; 2],
    /// Force per length of the centre line in N/mm, the mean.
    pub line: [f64; 2],
    /// Least squeeze along the groove as a fraction of the cord, at the
    /// place the interface lifts off most; with a ring of the norm.
    pub squeeze: [Option<f64>; 2],
    /// Squeeze of the installed ring and least squeeze of the norm.
    pub installed: Option<[f64; 2]>,
    /// The force follows the squeeze of the cord.
    pub follows: bool,
}
