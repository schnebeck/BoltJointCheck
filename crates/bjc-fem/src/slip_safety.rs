// BoltJointCheck - crates/bjc-fem/src/slip_safety.rs
// Safety against slipping at every bolt from the friction of its interfaces.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 2:2014-12, 7.4, R12, lets the safety against slipping
//! follow VDI 2230 Blatt 1 with values of the model. At a bolt the
//! interface holds as long as its friction suffices for the loads passed
//! on there. Both are measured along the slip the loads drive (see
//! `slip_mode`): the work rate of the shear the loads add, and that of
//! full friction mu p over the closed pairs. The bolt beside the interface
//! carries shear and torsion of its own; they count with the speed of the
//! slip at the bolt axis and its rate of turn. Their ratio is the use
//! eta; the clamp force that would just hold is F_KQ = eta F_KR, and the
//! safety is S_G = F_KR / F_KQ = 1 / eta, as in Blatt 1, R12. A
//! transverse force alone gives F_KQ = F_Q / mu, a torque about a central
//! bolt F_KQ = M_T / (mu r) with the friction radius r of the pressure in
//! the model.
//!
//! Without a transverse force and a torque about the bolt axis among the
//! loads no slip is driven: the shear the loads add then only follows the
//! deformation of the parts and sums to nothing, and the safety is
//! infinite.
//!
//! An interface that has opened over the whole part of the bolt has no
//! friction left there. Under a load that drives a slip its safety is zero,
//! and no clamp force F_KQ follows from it.
//!
//! Every closed pair takes friction up to mu p, and the pairs reach that
//! limit already while the preload is applied, as the parts spread
//! radially against each other. That share of sliding pairs says nothing
//! about the joint as a whole; the safety does.

use bjc_core::model::Joint;

use crate::bolt_clamp::BoltClamp;
use crate::result::{BoltResult, SlipAt};

/// The slipping at one bolt that carries `shear` and `torsion` itself, at
/// the interface where the use is largest.
pub fn slip_at(clamp: &BoltClamp, shear: f64, torsion: f64) -> SlipAt {
    let mut found = SlipAt::UNKNOWN;
    let mut most = -1.0;
    let clamped = clamp.faces.iter().filter(|face| face.preload > 0.0);
    for face in clamped {
        let demand = face.demand.max(0.0) + face.speed * shear + face.turn * torsion;
        let eta = if face.clamp <= 0.0 || (demand > 0.0 && face.capacity <= 0.0) {
            f64::INFINITY
        } else if demand > 0.0 {
            demand / face.capacity
        } else {
            0.0
        };
        if eta > most {
            most = eta;
            found = SlipAt {
                friction_clamp: if eta.is_finite() {
                    eta * face.clamp
                } else {
                    f64::INFINITY
                },
                residual: face.clamp,
                safety: 1.0 / eta,
            };
        }
    }
    found
}

/// Sets the slipping of every bolt from its clamp forces, once the shear
/// and the torsion of the bolts are known.
pub fn fill(joint: &Joint, results: &mut [BoltResult], clamps: &[BoltClamp]) {
    let driven = joint
        .loads
        .iter()
        .any(|load| load.force[0] != 0.0 || load.force[2] != 0.0 || load.moment[1] != 0.0);
    for (result, clamp) in results.iter_mut().zip(clamps) {
        result.slip = if driven {
            slip_at(clamp, result.shear, result.torsion)
        } else {
            SlipAt {
                friction_clamp: 0.0,
                residual: result.residual_clamp,
                safety: f64::INFINITY,
            }
        };
    }
}
