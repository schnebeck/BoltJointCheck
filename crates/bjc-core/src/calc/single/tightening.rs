// BoltJointCheck - crates/bjc-core/src/calc/single/tightening.rs
// Assembly preload and tightening torque of a bolt.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, (R7/2), Tables A1 to A4 and (R13/1).

use super::equations;
use crate::assembly::JointKind;
use crate::data::thread::Thread;
use crate::fastener::Fastener;
use crate::fittings::Turned;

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
pub(super) fn tightening_torque(
    fastener: &Fastener,
    kind: JointKind,
    thread: &Thread,
    preload: f64,
) -> f64 {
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
