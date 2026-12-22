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
//! The bolt with the largest range counts, also where the loads press it;
//! it can be another one than the bolt with the largest nominal stress.
//!
//! A ratio below zero reverses the loads, see `reversal`: the state with
//! the larger stress of a bolt counts as the upper one, and the clamp loads
//! are the worse ones of both states.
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

use super::loading::{furthest, Loading};
use super::reversal::{self, reverses, Added};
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
    /// For loads that reverse it is the smaller one of the upper state and
    /// of the lower state divided by the amount of the load ratio, so the
    /// safety with the upper loads holds for both.
    pub clamp: f64,
    /// F_SA and M_SA of the same model with the free loaded thread of the
    /// bolts at the stress diameter d_S, where the model gives them.
    pub stress_thread: Option<[Vec<f64>; 2]>,
    /// F_SAu and M_SAu under the lower working loads, where the model gives
    /// them.
    pub lower: Option<[Vec<f64>; 2]>,
    /// The same with the stress diameter d_S in the free loaded thread.
    pub lower_thread: Option<[Vec<f64>; 2]>,
    /// Clamp loads at every bolt, where the model gives them; the worse
    /// ones of both states for loads that reverse.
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

impl ClampAt {
    /// The worse value of two load states, each on its own.
    pub fn worse(self, other: ClampAt) -> ClampAt {
        ClampAt {
            residual: self.residual.min(other.residual),
            relief: self.relief.max(other.relief),
            friction: self.friction.max(other.friction),
            slip: self.slip.min(other.slip),
        }
    }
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
    /// The bolt with the largest alternating stress and that stress; none
    /// where it is not evaluated.
    pub swing: Option<(usize, f64)>,
    /// Largest mean additional force (F_SAo + F_SAu) / 2 of the bolts in N,
    /// Eq. (172) of Blatt 1.
    pub mean: f64,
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
    /// F_SAmax, the alternating stress and the mean additional force.
    pub fn loading(&self) -> Loading {
        Loading {
            additional: self.force.max(0.0),
            amplitude: self.swing.map_or(0.0, |(_, stress)| stress),
            mean: self.mean,
            bending: self.bending_stress,
            axial: 0.0,
            stress: self.stress,
            swing_bolt: self.swing.map(|(bolt, _)| bolt),
        }
    }
}

impl Taken {
    /// Takes the governing bolts of loads that reverse; unchanged without
    /// the lower state. The bending of the other state has the opposite
    /// sign, so its stress is that of the same fibre.
    fn reversed(mut self, states: &[[Added; 2]], section: [f64; 2]) -> Taken {
        let Some(found) = reversal::governing(states, section) else {
            return self;
        };
        let [area, modulus] = section;
        let [force, moment] = found.other;
        self.bolt = found.bolt;
        self.force = found.upper[0];
        self.moment = found.upper[1].abs();
        self.stress = reversal::nominal(found.upper, section);
        self.bending_stress = self.moment / modulus;
        self.lower = Some([force, force / area - moment.abs() / modulus]);
        self
    }

    /// Takes the bolt with the largest range between its `states` and the
    /// largest mean additional force; a bolt below its preload counts with
    /// the preload alone.
    fn swinging(mut self, states: &[[Added; 2]], section: [f64; 2], ratio: f64) -> Taken {
        let range = |state: &[Added; 2]| reversal::half_range(*state, section, ratio);
        let ranges: Vec<f64> = states.iter().map(range).collect();
        self.swing = furthest(&ranges, self.bolt);
        let mean = |[one, other]: &[Added; 2]| (one[0].max(0.0) + other[0].max(0.0)) / 2.0;
        self.mean = states.iter().map(mean).fold(0.0, f64::max);
        self
    }
}

/// The loads of every bolt under the upper and the lower working loads. The
/// lower state is the preload alone for a load ratio of zero; none where the
/// model has to give it and does not.
fn states(supplied: &Supplied, ratio: f64) -> Option<Vec<[Added; 2]>> {
    let upper = supplied.forces.iter().zip(&supplied.moments);
    let upper = upper.map(|(force, moment)| [*force, *moment]);
    if ratio == 0.0 {
        return Some(upper.map(|state| [state, [0.0; 2]]).collect());
    }
    let [forces, moments] = supplied.lower.as_ref()?;
    let count = supplied.forces.len();
    if forces.len() != count || moments.len() != count {
        return None;
    }
    let lower = forces.iter().zip(moments);
    let lower = lower.map(|(force, moment)| [*force, *moment]);
    Some(
        upper
            .zip(lower)
            .map(|(upper, lower)| [upper, lower])
            .collect(),
    )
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
    let nominal = |force: f64, moment: f64| reversal::nominal([force, moment], [area, modulus]);
    let stress = |index: usize| nominal(supplied.forces[index], supplied.moments[index]);
    let mut bolt = 0;
    for index in 1..supplied.forces.len() {
        if stress(index) > stress(bolt) {
            bolt = index;
        }
    }
    let ratio = joint.assembly.load_ratio;
    let states = states(supplied, ratio);
    let lower = states.as_ref().filter(|_| ratio != 0.0).map(|states| {
        let [_, [force, moment]] = states[bolt];
        [force, nominal(force, moment)]
    });
    let found = Taken {
        bolt,
        preload: supplied.preload,
        force: supplied.forces[bolt],
        moment: supplied.moments[bolt].abs(),
        stress: stress(bolt),
        bending_stress: supplied.moments[bolt].abs() / modulus,
        fatigue: states.is_some(),
        lower,
        swing: None,
        mean: supplied.forces[bolt].max(0.0),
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
    };
    let Some(states) = states else {
        return Ok(found);
    };
    let section = [area, modulus];
    let found = match reverses(ratio) {
        true => found.reversed(&states, section),
        false => found,
    };
    Ok(found.swinging(&states, section, ratio))
}

/// Index and value of the smallest entry; none for no entry.
fn smallest(values: &[f64]) -> Option<(usize, f64)> {
    let pairs = values.iter().copied().enumerate();
    let pairs = pairs.filter(|(_, value)| value.is_finite());
    pairs.reduce(|found, next| if next.1 < found.1 { next } else { found })
}
