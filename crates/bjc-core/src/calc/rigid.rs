// BoltJointCheck - crates/bjc-core/src/calc/rigid.rs
// Bolt loads by rigid body mechanics: resultant at the centroid, linear distribution.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 2:2014-12, section 6.3.1 (bolt arrays that are not
//! rotationally symmetrical), equal nominal diameters in the array.
//!
//! - Centroid of the array: Eq. (1), (2).
//! - Transverse forces: an even share of the force plus a share of the moment
//!   about y that grows with the distance from the centroid, Eq. (12) to (15).
//! - Axial forces: an even share of the tensile force plus the share of the
//!   bending moments in the simplified form that keeps the Steiner component
//!   only, Eq. (19) and (25).
//!
//! - Internal pressure on a circular plate clamped all round on the bolt
//!   circle, 6.3.2.4: the plate moment M = D_I p A_I / (8 n_S) of Eq.
//!   (43) adds F_AM = p A_I / (4 n_S) to each bolt, Eq. (44), a quarter of
//!   the share F_A = p A_I / n_S of Eq. (45); F_Amax = 1.25 p A_I / n_S,
//!   Eq. (46). A load marked as such pressure gives p A_I as its F_y.
//!
//! - Torque about the bolt axis: bolts that all stand in S have no lever
//!   arm; each carries an even share M_Y of the moment about y by friction
//!   in its interface, VDI 2230 Blatt 1, (R2/1), as the central bolt of
//!   example B3.
//!
//! Eq. (19) holds in the principal axes of the array. The second moments are
//! therefore diagonalized first, which also covers arrays whose principal
//! axes are turned against x and z.
//!
//! - Fixed axis of rotation, 6.3.1.4 with Eq. (23): where the joint tilts
//!   about the edge of its interface, the bending moment M turns about
//!   the line parallel to M through the edge on the pressed side. A bolt
//!   at the distance d_i from that line carries M d_i / sum d^2; the edge
//!   takes the sum of these forces as pressure. The interface is the
//!   outline of the two bodies at y = 0; the edge is the inner one of
//!   their two edges, which is exact where one outline lies within the
//!   other. A single bolt or a bolt row then carries a moment about its
//!   own line as well. A moment that turns around presses the opposite
//!   edge, so the lower loads of a load ratio below zero have lever arms
//!   of their own.

use super::rigid_axial::axial_loads;
use super::row_shear::row_shear;
use super::single::reversal::reverses;
use super::CalcError;
use crate::model::Joint;

/// All loads reduced to the centroid S of the bolt array.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resultant {
    /// Position of S as x and z.
    pub centroid: [f64; 2],
    /// Components along x, y and z; y is the axial direction.
    pub force: [f64; 3],
    /// Moments about x, y and z; y is the torsional moment.
    pub moment: [f64; 3],
    /// Sum p A_I of the axial forces of internal pressure on a circular
    /// plate, 6.3.2.4.
    pub plate_force: f64,
}

impl Resultant {
    /// The same loads times `ratio`.
    fn scaled(&self, ratio: f64) -> Resultant {
        Resultant {
            centroid: self.centroid,
            force: self.force.map(|part| ratio * part),
            moment: self.moment.map(|part| ratio * part),
            plate_force: ratio * self.plate_force,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltLoad {
    /// Axial force F_A under the upper loads, tension positive.
    pub axial: f64,
    /// Axial force under the lower loads, the upper ones times the load
    /// ratio.
    pub axial_lower: f64,
    /// Transverse force F_q as components along x and z.
    pub shear: [f64; 2],
    /// Torque M_Y about the bolt axis that the interface of the bolt
    /// carries by friction, N mm.
    pub torque: f64,
}

impl BoltLoad {
    /// Resulting transverse force, Eq. (15).
    pub fn shear_magnitude(&self) -> f64 {
        self.shear[0].hypot(self.shear[1])
    }
}

pub fn resultant(joint: &Joint) -> Result<Resultant, CalcError> {
    let bolts = joint.bolts();
    let Some(first) = bolts.first() else {
        return Err(CalcError::NoBolts);
    };
    // From Eq. (11) on the guideline assumes one nominal diameter in the array.
    if bolts.iter().any(|bolt| bolt.diameter != first.diameter) {
        return Err(CalcError::MixedDiameters);
    }
    let count = joint.bolts().len() as f64;
    let centroid = [
        joint.bolts().iter().map(|bolt| bolt.x).sum::<f64>() / count,
        joint.bolts().iter().map(|bolt| bolt.z).sum::<f64>() / count,
    ];
    let mut force = [0.0; 3];
    let mut moment = [0.0; 3];
    let mut plate_force = 0.0;
    for load in &joint.loads {
        let arm = [
            load.point[0] - centroid[0],
            load.point[1],
            load.point[2] - centroid[1],
        ];
        let transfer = cross(arm, load.force);
        if load.plate_pressure {
            plate_force += load.force[1];
        }
        for axis in 0..3 {
            force[axis] += load.force[axis];
            moment[axis] += load.moment[axis] + transfer[axis];
        }
    }
    Ok(Resultant {
        centroid,
        force,
        moment,
        plate_force,
    })
}

pub fn distribute(joint: &Joint) -> Result<(Resultant, Vec<BoltLoad>), CalcError> {
    let total = resultant(joint)?;
    let offsets: Vec<[f64; 2]> = joint
        .bolts()
        .iter()
        .map(|bolt| [bolt.x - total.centroid[0], bolt.z - total.centroid[1]])
        .collect();
    let count = offsets.len() as f64;
    let ratio = joint.assembly.load_ratio;
    let upper = axial_loads(joint, &offsets, &total)?;
    let lower = match joint.assembly.tilt_edge && reverses(ratio) {
        true => axial_loads(joint, &offsets, &total.scaled(ratio))?,
        false => upper.iter().map(|load| ratio * load).collect(),
    };
    let (twist, torque) = twist_rate(&offsets, &total);
    let uneven = uneven_shear(joint, &total);
    let loads = offsets
        .iter()
        .zip(uneven)
        .zip(upper.into_iter().zip(lower))
        .map(|((offset, extra), (axial, axial_lower))| BoltLoad {
            axial,
            axial_lower,
            shear: [
                total.force[0] / count + twist * offset[1] + extra[0],
                total.force[2] / count - twist * offset[0] + extra[1],
            ],
            torque: torque / count,
        })
        .collect();
    Ok((total, loads))
}

/// Deviation of every bolt from its even share of the transverse force
/// along a bolt row, VDI 2230 Blatt 2, 6.6.3.2; zero where the joint has
/// no such row or does not ask for it.
fn uneven_shear(joint: &Joint, total: &Resultant) -> Vec<[f64; 2]> {
    let count = joint.bolts().len();
    let row = joint
        .assembly
        .row_shear
        .then(|| row_shear(joint, total.centroid))
        .flatten();
    let Some(row) = row else {
        return vec![[0.0; 2]; count];
    };
    let [ex, ez] = row.direction;
    let along = total.force[0] * ex + total.force[2] * ez;
    let even = 1.0 / count as f64;
    row.shares
        .iter()
        .map(|share| [(share - even) * along * ex, (share - even) * along * ez])
        .collect()
}

/// Transverse force per unit of distance from S caused by the moment about
/// y, M_Y divided by the sum of the squared distances, Eq. (12), and the
/// torque the bolts carry about their own axes: all of M_Y when every bolt
/// stands in S, none otherwise.
fn twist_rate(offsets: &[[f64; 2]], total: &Resultant) -> (f64, f64) {
    let polar: f64 = offsets.iter().map(|o| o[0] * o[0] + o[1] * o[1]).sum();
    let torsion = total.moment[1];
    if polar > 0.0 {
        return (torsion / polar, 0.0);
    }
    (0.0, torsion)
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
