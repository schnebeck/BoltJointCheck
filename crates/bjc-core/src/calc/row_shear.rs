// BoltJointCheck - crates/bjc-core/src/calc/row_shear.rs
// Uneven transverse forces along a bolt row in the direction of the load.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 2:2014-12, 6.6.3.2 with Eq. (62) to (72).
//!
//! A transverse force along a bolt row does not spread evenly: the
//! interface holds over its whole length, and the elastic plate passes
//! the force on from bolt to bolt. The transverse stiffness ratio
//! kappa = t / ((1 + nu) w l_K) of Eq. (67) compares the shear stiffness
//! of the interface over the pitch t with the longitudinal stiffness of
//! the plate of thickness w l_K / 2.
//!
//! - Tapped thread joint: the part with the internal thread counts as
//!   rigid. Bolt i, counted from the end away from the load introduction,
//!   carries (1 + kappa)^(i-1) / sum (1 + kappa)^(j-1) of the force,
//!   Eq. (68) and (72); the bolt at the load introduction carries most,
//!   Eq. (69).
//! - Through-bolt joint of two plates of equal thickness: the mean of
//!   both counting directions, Eq. (70); the two outer bolts carry most,
//!   Eq. (71).
//!
//! The component of the transverse force across the row stays even,
//! Eq. (61). The bolts lie on one line; the pitch t is the length of the
//! row over n_SR - 1, nu belongs to the body under the head, and l_K to
//! the type of the first bolt. The load introduction is the side of the
//! row centre on which the loads act, weighted by their force along the
//! row.

use super::single::resilience::clamp_length;
use crate::assembly::JointKind;
use crate::model::Joint;

/// Spread across the row, relative to its length, that still counts as
/// one line.
const STRAIGHT: f64 = 1e-6;

/// The bolts of a row and how they share the force along it.
#[derive(Debug, Clone, PartialEq)]
pub struct RowShear {
    /// Unit vector along the row as x and z.
    pub direction: [f64; 2],
    /// Pitch t between neighbouring bolts.
    pub pitch: f64,
    /// Transverse stiffness ratio kappa, Eq. (67).
    pub ratio: f64,
    /// Share F_qi / F_QB of every bolt, in the order of the bolts.
    pub shares: Vec<f64>,
}

/// kappa = t / ((1 + nu) w l_K), Eq. (67).
pub fn stiffness_ratio(pitch: f64, poisson: f64, coefficient: f64, clamp_length: f64) -> f64 {
    pitch / ((1.0 + poisson) * coefficient * clamp_length)
}

/// Shares of a tapped thread joint from bolt 1 at the end away from the
/// load introduction to bolt n_SR, Eq. (68) and (72).
pub fn tapped_shares(count: usize, ratio: f64) -> Vec<f64> {
    let rises: Vec<f64> = (0..count)
        .map(|index| (1.0 + ratio).powi(index as i32))
        .collect();
    let sum: f64 = rises.iter().sum();
    rises.iter().map(|rise| rise / sum).collect()
}

/// Shares of a through-bolt joint, symmetric over the row, Eq. (70).
pub fn through_shares(count: usize, ratio: f64) -> Vec<f64> {
    let tapped = tapped_shares(count, ratio);
    (0..count)
        .map(|index| 0.5 * (tapped[index] + tapped[count - 1 - index]))
        .collect()
}

/// The row of the joint and its shares; none where the bolts do not lie
/// on one line.
pub fn row_shear(joint: &Joint, centroid: [f64; 2]) -> Option<RowShear> {
    let bolts = joint.bolts();
    let offsets: Vec<[f64; 2]> = bolts
        .iter()
        .map(|bolt| [bolt.x - centroid[0], bolt.z - centroid[1]])
        .collect();
    let far = offsets
        .iter()
        .copied()
        .max_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1])))?;
    let reach = far[0].hypot(far[1]);
    if bolts.len() < 2 || reach <= 0.0 {
        return None;
    }
    let direction = [far[0] / reach, far[1] / reach];
    let along = |o: &[f64; 2]| o[0] * direction[0] + o[1] * direction[1];
    let across = |o: &[f64; 2]| o[1] * direction[0] - o[0] * direction[1];
    if offsets.iter().any(|o| across(o).abs() > STRAIGHT * reach) {
        return None;
    }
    let positions: Vec<f64> = offsets.iter().map(along).collect();
    let low = positions.iter().copied().fold(f64::MAX, f64::min);
    let high = positions.iter().copied().fold(f64::MIN, f64::max);
    let count = bolts.len();
    let pitch = (high - low) / (count - 1) as f64;
    let fastener = &joint.fasteners[bolts[0].fastener];
    let poisson = joint
        .bodies
        .last()
        .map_or(0.3, |body| body.material.poisson);
    let kind = joint.assembly.joint_kind;
    let ratio = stiffness_ratio(
        pitch,
        poisson,
        kind.coefficient(),
        clamp_length(joint, fastener),
    );
    let ranked = match kind {
        JointKind::Tapped => tapped_shares(count, ratio),
        JointKind::Through => through_shares(count, ratio),
    };
    let toward_high = introduction(joint, centroid, direction) >= 0.0;
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by(|a, b| positions[*a].total_cmp(&positions[*b]));
    if !toward_high {
        order.reverse();
    }
    let mut shares = vec![0.0; count];
    for (rank, bolt) in order.into_iter().enumerate() {
        shares[bolt] = ranked[rank];
    }
    Some(RowShear {
        direction,
        pitch,
        ratio,
        shares,
    })
}

/// Position of the load introduction along the row, relative to the
/// centroid: the mean of the load points, weighted by the force along the
/// row.
fn introduction(joint: &Joint, centroid: [f64; 2], direction: [f64; 2]) -> f64 {
    let mut weighted = 0.0;
    let mut weight = 0.0;
    for load in &joint.loads {
        let force = (load.force[0] * direction[0] + load.force[2] * direction[1]).abs();
        let position = (load.point[0] - centroid[0]) * direction[0]
            + (load.point[2] - centroid[1]) * direction[1];
        weighted += force * position;
        weight += force;
    }
    if weight > 0.0 {
        weighted / weight
    } else {
        0.0
    }
}
