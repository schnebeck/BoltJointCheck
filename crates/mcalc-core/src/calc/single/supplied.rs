// MCalc - crates/mcalc-core/src/calc/single/supplied.rs
// Bolt loads that a model delivers directly, prepared for the single-bolt verification.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 2:2014-12, 7.3.3.2 and 7.4. A model of class II
//! or higher gives the bolt loads directly (R3). The additional loads are
//! the differences between the load case and the preload case, Eq. (90).
//! The nominal stress of the additional loads follows Eq. (93). The static
//! check R8 adds the bending stress of M_SA to the tension, VDI 2230
//! Blatt 1:2015-11, Eq. (149), since a model gives the bending directly
//! (Blatt 2, 7.4, R8). A global
//! safety against slipping follows Eq. (94) with the residual clamp load.

use std::f64::consts::PI;

use super::checks::Loading;
use crate::calc::rigid::resultant;
use crate::calc::CalcError;
use crate::data::thread::Thread;
use crate::model::Joint;

/// Transverse forces and torsional moments below this size count as none.
const NEGLIGIBLE: f64 = 1e-6;

/// Results of the model for the bolts of one fastener type, in the order of
/// the joint.
#[derive(Debug, Clone, PartialEq)]
pub struct Supplied {
    /// Preload F_V of the bolts in the model in N.
    pub preload: f64,
    /// Additional bolt forces F_SA = F_S - F_V in N, Eq. (90).
    pub forces: Vec<f64>,
    /// Additional bending moments M_SA = M_S - M_V in N mm, Eq. (90).
    pub moments: Vec<f64>,
    /// Residual clamp load of the interface under the working loads in N.
    pub clamp: f64,
    /// F_SA and M_SA of the same model with the free loaded thread of the
    /// bolts at the stress diameter d_S, where the model gives them.
    pub stress_thread: Option<[Vec<f64>; 2]>,
}

/// Global safety against slipping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slip {
    /// The loads hold no transverse force.
    NoLoad,
    /// Eq. (94) covers transverse forces only; a torsional moment about the
    /// bolt axis or a field without a common resultant is not evaluated.
    Open,
    /// S_G of Eq. (94) with the residual clamp load in place of F_V.
    Safety(f64),
}

/// What the verification takes from the model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Taken {
    /// Index of the highest loaded bolt among the bolts of the type.
    pub bolt: usize,
    pub preload: f64,
    /// F_SA and M_SA of that bolt.
    pub force: f64,
    pub moment: f64,
    /// Its nominal stress sigma_SAb, Eq. (93).
    pub stress: f64,
    /// Nominal bending stress M_SA / W_S of that bolt.
    pub bending_stress: f64,
    /// The alternating stress is evaluated: the lower state is the preload
    /// alone. Other load ratios need a second load case of the model.
    pub fatigue: bool,
    pub slip: Slip,
    /// Clamp load F_KP that the joint asks for at every bolting point.
    pub clamp_required: f64,
}

impl Taken {
    /// F_SAmax and the alternating stress (sigma_SAbo - sigma_SAbu) / 2 with
    /// sigma_SAbu = 0 for the preload alone.
    pub fn loading(&self) -> Loading {
        let amplitude = if self.fatigue { self.stress / 2.0 } else { 0.0 };
        let additional = self.force.max(0.0);
        Loading {
            additional,
            amplitude,
            mean: if self.fatigue {
                additional / 2.0
            } else {
                additional
            },
            bending: self.bending_stress,
        }
    }
}

fn slip(joint: &Joint, clamp: f64) -> Slip {
    let Ok(total) = resultant(joint) else {
        return Slip::Open;
    };
    let transverse = total.force[0].hypot(total.force[2]);
    if total.moment[1].abs() > NEGLIGIBLE {
        return Slip::Open;
    }
    if transverse <= NEGLIGIBLE {
        return Slip::NoLoad;
    }
    Slip::Safety(joint.assembly.friction_interface * clamp / transverse)
}

/// Picks the bolt with the largest nominal stress of the additional loads.
pub(super) fn take(
    joint: &Joint,
    thread: &Thread,
    supplied: &Supplied,
) -> Result<Taken, CalcError> {
    let complete = supplied.forces.len() == supplied.moments.len();
    if supplied.forces.is_empty() || !complete {
        return Err(CalcError::NoBolts);
    }
    let area = thread.stress_area();
    let modulus = PI / 32.0 * thread.stress_diameter().powi(3);
    let stress =
        |index: usize| supplied.forces[index] / area + supplied.moments[index].abs() / modulus;
    let mut bolt = 0;
    for index in 1..supplied.forces.len() {
        if stress(index) > stress(bolt) {
            bolt = index;
        }
    }
    Ok(Taken {
        bolt,
        preload: supplied.preload,
        force: supplied.forces[bolt],
        moment: supplied.moments[bolt].abs(),
        stress: stress(bolt),
        bending_stress: supplied.moments[bolt].abs() / modulus,
        fatigue: joint.assembly.load_ratio == 0.0,
        slip: slip(joint, supplied.clamp),
        clamp_required: joint.assembly.clamp_load,
    })
}
