// BoltJointCheck - crates/bjc-core/src/calc/single/preload.rs
// Required and permitted assembly preload and the tightening torque.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, calculation steps R2, R4 to R7, R12 and R13.
//!
//! The thermal preload change Delta F_Vth raises the minimum assembly
//! preload only as a loss, (R5/1), and lowers the residual clamp load only
//! as a loss, (R12/1); a thermal gain counts as none there.
//!
//! The working load relieves the interface by (1 - Phi) F_A. For the bolt
//! loads of a rigid body model VDI 2230 Blatt 2:2014-12, note a) of Figure 2,
//! asks for the load introduction factor n = 0 here, that is Phi = 0; with a
//! given factor n the load factor is Phi_n = n Phi_K.
//!
//! Friction grip, (R2/1): F_KQerf = (F_q + M_Y / r_a) / (q mu_T), with the
//! torque M_Y about the bolt axis and the mean friction radius r_a of the
//! interface.
//!
//! Loads that reverse count in the worse one of both states, see `reversal`.

use super::eccentric::Opening;
use super::equations;
use super::resilience::Resilience;
use super::reversal::larger;
use super::thermal::Thermal;
use crate::assembly::{Assembly, JointKind};
use crate::calc::rigid::BoltLoad;
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::fittings::Turned;

/// Loads and clamp loads at one bolting point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Demand {
    /// Axial working load F_A; the larger one of both states where the
    /// loads reverse.
    pub axial: f64,
    /// Transverse load F_q.
    pub shear: f64,
    /// Torque M_Y about the bolt axis in N mm.
    pub torque: f64,
    /// Clamp load F_KQ required for friction grip against F_q and M_Y,
    /// (R2/1) and (R12/2).
    pub clamp_friction: f64,
    /// Clamp load F_KA that prevents opening, (R2/3); zero for a
    /// concentric bolting point.
    pub clamp_opening: f64,
    /// Required clamp load F_Kerf: the larger one of F_KQ and F_KP + F_KA, (R2/4).
    pub clamp_required: f64,
    /// Minimum assembly preload F_Mmin, (R5/1).
    pub preload_min: f64,
    /// Relief F_PA = (1 - Phi) F_A of the interface, (R5/1).
    pub relieved: f64,
    /// Smallest residual clamp load F_KRmin, (R12/1), or F_KR1min of a
    /// bolt tightened beyond the yield point, Eq. (164).
    pub clamp_residual: f64,
    /// Safety against slipping S_G, (R12/4); none without transverse load.
    pub slip_safety: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Preload {
    /// Loss of preload F_Z by embedding, (R4/1).
    pub embedding_loss: f64,
    /// Largest F_Mmin of all bolting points.
    pub required_min: f64,
    /// Index of the bolt that requires the largest F_Mmin.
    pub governing: usize,
    /// Maximum assembly preload F_Mmax, (R6/1).
    pub required_max: f64,
    /// Permitted assembly preload F_Mzul, (R7/2).
    pub permitted: f64,
    /// Assembly preload F_MTab of Tables A1 to A4 at nu and mu_Gmin; it
    /// differs from F_Mzul beyond the yield point.
    pub tabulated: f64,
    /// Tightening torque M_A for F_Mzul in N mm, (R13/1).
    pub torque: f64,
    /// Thermal preload change, (R4/2) and Eq. (117); positive for a loss.
    pub thermal: Thermal,
    pub demands: Vec<Demand>,
}

/// Thread term P / (pi d_2) + 1.155 mu_Gmin of Eq. (124).
pub fn thread_term(fastener: &Fastener, thread: &Thread) -> f64 {
    equations::thread_term(thread.pitch, thread.d2, fastener.friction_thread)
}

/// Assembly preload of (R7/2) at the utilization `utilization` of the
/// yield point and the coefficient of friction `friction` in the thread,
/// with the smallest cross-section A_0 and its diameter d_0: A_S and d_S of
/// a shank bolt, A_T and d_T of a waisted bolt, the ring and its plastic
/// diameter of a hollow bolt.
pub fn preload_at(
    fastener: &Fastener,
    thread: &Thread,
    proof_stress: f64,
    [utilization, friction]: [f64; 2],
) -> f64 {
    let section = fastener.smallest_section(thread);
    let [area, diameter] = [section.area(), section.plastic_diameter()];
    let term = equations::thread_term(thread.pitch, thread.d2, friction);
    equations::permitted_preload(area, diameter, utilization, proof_stress, thread.d2, term)
}

/// Assembly preload F_MTab of Tables A1 to A4: (R7/2) with nu and mu_Gmin.
pub fn tabulated_preload(fastener: &Fastener, thread: &Thread, proof_stress: f64) -> f64 {
    let values = [fastener.utilization, fastener.friction_thread];
    preload_at(fastener, thread, proof_stress, values)
}

/// Permitted assembly preload F_Mzul: F_MTab, or F_MTab / nu of a bolt
/// tightened beyond the yield point, (R7/2) with nu = 1.
pub(super) fn permitted_preload(fastener: &Fastener, thread: &Thread, proof_stress: f64) -> f64 {
    let utilization = match fastener.beyond_yield {
        Some(_) => 1.0,
        None => fastener.utilization,
    };
    let values = [utilization, fastener.friction_thread];
    preload_at(fastener, thread, proof_stress, values)
}

/// Friction diameter D_Km of the part that is turned and the factor on the
/// friction coefficient under it. On a flat seat D_Km is the mean of the
/// outside and the inside diameter of the bearing surface, Eq. (128), and
/// the factor is one; the seat is the washer, if there is one, and the
/// clamped part with its hole or chamfer otherwise, Eq. (129). A countersunk head turns in its
/// cone: D_Km is the mean diameter of the bearing ring and the normal force
/// on the cone raises the friction by 1 / sin(alpha / 2), an assumption
/// outside VDI 2230.
pub fn friction_seat(fastener: &Fastener, kind: JointKind) -> (f64, f64) {
    let turned = fastener.turned_part(kind);
    if let (Turned::Head, Some(cone)) = (turned, fastener.cone()) {
        return (cone.bearing_diameter(), cone.friction_factor());
    }
    let (bearing, washer) = match turned {
        Turned::Head => (fastener.head_diameter, fastener.washer_head.as_ref()),
        Turned::Nut => (fastener.nut.bearing_diameter, fastener.nut_washer(kind)),
    };
    let outer = washer.map_or(bearing, |washer| bearing.min(washer.outer));
    let inner = washer.map_or(fastener.bearing_inner(), |washer| washer.inner);
    ((outer + inner) / 2.0, 1.0)
}

/// Tightening torque M_A, (R13/1).
fn tightening_torque(fastener: &Fastener, kind: JointKind, thread: &Thread, preload: f64) -> f64 {
    let (friction_diameter, factor) = friction_seat(fastener, kind);
    equations::tightening_torque(
        preload,
        thread.pitch,
        thread.d2,
        fastener.friction_thread,
        friction_diameter,
        factor * fastener.friction_head,
    )
}

/// Values that are the same at every bolting point.
pub(super) struct Common {
    embedding_loss: f64,
    permitted: f64,
    tabulated: f64,
    friction_radius: f64,
    /// Share 1 - Phi of the axial load that relieves the interface.
    relief: f64,
    /// Tightening factor alpha_A.
    tightening_factor: f64,
    /// Thermal preload change, Eq. (117) and (118).
    thermal: Thermal,
}

impl Common {
    /// `thermal` is the thermal preload change, Eq. (117) and (118).
    pub(super) fn new(
        fastener: &Fastener,
        thread: &Thread,
        proof_stress: f64,
        resilience: &Resilience,
        thermal: Thermal,
    ) -> Common {
        Common {
            embedding_loss: equations::embedding_loss(
                fastener.embedding,
                resilience.bolt,
                resilience.parts,
            ),
            permitted: permitted_preload(fastener, thread, proof_stress),
            tabulated: tabulated_preload(fastener, thread, proof_stress),
            friction_radius: fastener.friction_radius_with(resilience.solid.outer),
            relief: 1.0 - resilience.factor_clamp,
            tightening_factor: fastener.tightening_factor,
            thermal,
        }
    }
}

/// `opening` holds the clamp loads F_KA of (R2/3) and the relief of M_B.
fn demand(assembly: &Assembly, load: &BoltLoad, common: &Common, opening: Opening) -> Demand {
    let shear = load.shear_magnitude();
    let torque = load.torque;
    let grip = shear + torque.abs() / common.friction_radius;
    let clamp_friction = grip / (assembly.interfaces * assembly.friction_interface);
    let ratio = assembly.load_ratio;
    let opening_load = opening.per_axial * load.axial + opening.moment;
    let clamp_opening = larger(opening_load, ratio).max(0.0);
    let clamp_required = clamp_friction.max(assembly.clamp_load + clamp_opening);
    // A compressive axial load raises the clamp load at the interface (VDI
    // 2230 Blatt 1, 3.2, at Eq. (7)). (R5/1) asks for the largest relief of
    // the joint; under such a load that is the state without the load.
    let relieved = larger(common.relief * load.axial + opening.relief, ratio);
    // (R12/1) with Delta F_Vth of Eq. (117) at the preload at room
    // temperature F_Mzul / alpha_A - F_Z.
    let room = common.permitted / common.tightening_factor - common.embedding_loss;
    let clamp_residual = room - relieved - common.thermal.at(room).max(0.0);
    let slip_safety = (clamp_friction > 0.0).then(|| clamp_residual / clamp_friction);
    Demand {
        axial: larger(load.axial, ratio),
        shear,
        torque,
        relieved,
        clamp_friction,
        clamp_opening,
        clamp_required,
        preload_min: equations::min_assembly_preload(
            clamp_required,
            relieved.max(0.0),
            common.embedding_loss,
            common.thermal.change.max(0.0),
        ),
        clamp_residual,
        slip_safety,
    }
}

/// Preload of the bolts of the type `fastener`; `loads` holds their loads
/// and at least one bolt. `opening` holds the clamp loads F_KA that
/// prevent opening, zero for a concentric bolting point.
/// `own` holds the values of every bolt with its own D_A; without them
/// every bolt has the values `common`.
pub(super) fn preload(
    assembly: &Assembly,
    fastener: &Fastener,
    thread: &Thread,
    common: Common,
    own: &[Common],
    loads: &[BoltLoad],
    opening: Opening,
) -> Preload {
    let of_bolt = |index: usize| own.get(index).unwrap_or(&common);
    let demands: Vec<Demand> = loads
        .iter()
        .enumerate()
        .map(|(index, load)| demand(assembly, load, of_bolt(index), opening))
        .collect();
    let (governing, required_min) = demands
        .iter()
        .map(|demand| demand.preload_min)
        .enumerate()
        .fold(
            (0, f64::MIN),
            |best, item| {
                if item.1 > best.1 {
                    item
                } else {
                    best
                }
            },
        );
    let permitted = common.permitted;
    Preload {
        embedding_loss: common.embedding_loss,
        required_min,
        governing,
        required_max: fastener.tightening_factor * required_min,
        permitted,
        tabulated: common.tabulated,
        torque: tightening_torque(fastener, assembly.joint_kind, thread, permitted),
        thermal: common.thermal,
        demands,
    }
}
