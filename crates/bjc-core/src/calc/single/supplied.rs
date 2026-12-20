// BoltJointCheck - crates/bjc-core/src/calc/single/supplied.rs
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
//!
//! The alternating stress of R9 is (sigma_SAbo - sigma_SAbu) / 2 with both
//! states of Eq. (93). For a load ratio of zero the lower state is the
//! preload alone; for a ratio above zero the model gives F_SAu and M_SAu
//! under the loads times the ratio, and without them R9 is not evaluated.
//!
//! R12 follows Blatt 1 with values of the model (Blatt 2, 7.4, R12): at
//! every bolt the model gives the clamp load F_KQ that would just hold the
//! loads passed on there by friction, and S_G = F_KR / F_KQ. The smallest
//! safety over the bolts of the type counts.
//!
//! The model gives the residual clamp load F_KR at every bolt as well; R2
//! asks of the smallest one at least the clamp load F_KP for sealing
//! (Blatt 2, 7.4, R2). The preload of the model is the smallest one in
//! service, F_Vmin.
//!
//! Lifting off follows from the model at that preload (Blatt 2, 7.4, R2):
//! the working loads must not open more of the interface than the preload
//! alone leaves open. A mesh places the edge of the contact no finer than
//! its elements, so a small share counts as none, see `OPENED_LIMIT`.

use std::f64::consts::PI;

use super::checks::Loading;
use crate::calc::rigid::resultant;
use crate::calc::CalcError;
use crate::data::thread::Thread;
use crate::model::Joint;

/// Transverse forces and torsional moments below this size count as none.
const NEGLIGIBLE: f64 = 1e-6;

/// Share of the interface area that may open under the working loads. The
/// value covers the resolution of the mesh; the guideline states none.
pub const OPENED_LIMIT: f64 = 0.02;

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
    /// F_SAu and M_SAu under the lower working loads, where the model gives
    /// them.
    pub lower: Option<[Vec<f64>; 2]>,
    /// The same with the stress diameter d_S in the free loaded thread.
    pub lower_thread: Option<[Vec<f64>; 2]>,
    /// Clamp loads at every bolt, where the model gives them.
    pub clamps: Option<Vec<ClampAt>>,
    /// Share of the interface area that the working loads open beyond the
    /// state under preload alone, the largest one of all interfaces.
    pub opened: Option<f64>,
}

/// Clamp loads of the model at one bolt in N.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClampAt {
    /// Residual clamp load F_KR under the working loads.
    pub residual: f64,
    /// Change of the plate force F_PA: clamp load under preload minus
    /// residual clamp load.
    pub relief: f64,
    /// Clamp load F_KQ that would just hold the transverse forces and the
    /// torques passed on at the bolt by friction.
    pub friction: f64,
    /// Safety against slipping S_G = F_KR / F_KQ at the bolt, at the
    /// interface where it is smallest; infinite without a transverse load.
    pub slip: f64,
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
    /// alone, or the model gives the lower state.
    pub fatigue: bool,
    /// F_SAu and the nominal stress sigma_SAbu of that bolt under the
    /// lower working loads; none where the lower state is the preload.
    pub lower: Option<[f64; 2]>,
    pub slip: Slip,
    /// The bolt with the smallest safety against slipping S_G of the model
    /// and that safety.
    pub slip_model: Option<(usize, f64)>,
    /// Clamp load F_KP that the joint asks for at every bolting point.
    pub clamp_required: f64,
    /// Share of the interface area that the working loads open.
    pub opened: Option<f64>,
    /// The bolt with the smallest residual clamp load F_KR and that load.
    pub residual: Option<(usize, f64)>,
    /// What R5 asks of the governing bolt; none without clamp loads.
    pub required: Option<super::supplied_preload::Required>,
}

impl Taken {
    /// F_SAmax and the alternating stress (sigma_SAbo - sigma_SAbu) / 2,
    /// sigma_SAbu = 0 for the preload alone; the mean additional force is
    /// (F_SAo + F_SAu) / 2.
    pub fn loading(&self) -> Loading {
        let additional = self.force.max(0.0);
        let [lower_force, lower_stress] = self.lower.unwrap_or([0.0, 0.0]);
        let (amplitude, mean) = if self.fatigue {
            let mean = (additional + lower_force.max(0.0)) / 2.0;
            ((self.stress - lower_stress).abs() / 2.0, mean)
        } else {
            (0.0, additional)
        };
        Loading {
            additional,
            amplitude,
            mean,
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
    let nominal = |force: f64, moment: f64| force / area + moment.abs() / modulus;
    let stress = |index: usize| nominal(supplied.forces[index], supplied.moments[index]);
    let mut bolt = 0;
    for index in 1..supplied.forces.len() {
        if stress(index) > stress(bolt) {
            bolt = index;
        }
    }
    let lower = supplied.lower.as_ref().and_then(|[forces, moments]| {
        let force = *forces.get(bolt)?;
        Some([force, nominal(force, *moments.get(bolt)?)])
    });
    let ratio = joint.assembly.load_ratio;
    Ok(Taken {
        bolt,
        preload: supplied.preload,
        force: supplied.forces[bolt],
        moment: supplied.moments[bolt].abs(),
        stress: stress(bolt),
        bending_stress: supplied.moments[bolt].abs() / modulus,
        fatigue: ratio == 0.0 || lower.is_some(),
        lower: lower.filter(|_| ratio > 0.0),
        slip: slip(joint, supplied.clamp),
        opened: supplied.opened,
        slip_model: supplied.clamps.as_deref().and_then(|clamps| {
            let safeties: Vec<f64> = clamps.iter().map(|clamp| clamp.slip).collect();
            smallest(&safeties)
        }),
        clamp_required: joint.assembly.clamp_load,
        required: None,
        residual: supplied.clamps.as_deref().and_then(|clamps| {
            let residuals: Vec<f64> = clamps.iter().map(|clamp| clamp.residual).collect();
            smallest(&residuals)
        }),
    })
}

/// Index and value of the smallest entry; none for no entry.
fn smallest(values: &[f64]) -> Option<(usize, f64)> {
    let pairs = values.iter().copied().enumerate();
    let pairs = pairs.filter(|(_, value)| value.is_finite());
    pairs.reduce(|found, next| if next.1 < found.1 { next } else { found })
}
