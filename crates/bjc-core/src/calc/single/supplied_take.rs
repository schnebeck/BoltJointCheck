// BoltJointCheck - crates/bjc-core/src/calc/single/supplied_take.rs
// Governing bolts and loads from the results of a finite element model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 2:2014-12, 7.4 with Eq. (90), (93) and (94); see
//! `supplied` for the steps.

use super::loading::{furthest, Loading};
use super::preload::Preload;
use super::reversal::{self, reverses, Added};
use super::supplied::{Slip, Supplied, Taken};
use super::supplied_preload::require;
use crate::calc::rigid::resultant;
use crate::calc::CalcError;
use crate::data::thread::Thread;
use crate::model::Joint;

/// Transverse forces and torsional moments below this size count as none.
const NEGLIGIBLE: f64 = 1e-6;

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

/// Picks the bolt with the largest nominal stress of the additional loads;
/// `section` holds A_S and W_S of the thread.
fn take(joint: &Joint, section: [f64; 2], supplied: &Supplied) -> Result<Taken, CalcError> {
    let complete = supplied.forces.len() == supplied.moments.len();
    if supplied.forces.is_empty() || !complete {
        return Err(CalcError::NoBolts);
    }
    let [area, modulus] = section;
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
    let found = match reverses(ratio) {
        true => found.reversed(&states, section),
        false => found,
    };
    Ok(found.swinging(&states, section, ratio))
}

/// F_SA and M_SA of every bolt for the checks. A single state stands beside
/// the preload alone, both states count where the loads reverse.
fn loading(taken: &Taken, supplied: &Supplied, ratio: f64) -> Loading {
    let known = states(supplied, ratio).filter(|_| reverses(ratio));
    let upper = supplied.forces.iter().zip(&supplied.moments);
    let states = known.unwrap_or_else(|| {
        upper
            .map(|(force, moment)| [[*force, *moment], [0.0; 2]])
            .collect()
    });
    let amounts =
        |[one, other]: [Added; 2]| [one, other].map(|[force, moment]| [force, moment.abs()]);
    Loading {
        states: states.into_iter().map(amounts).collect(),
        amplitude: taken.swing.map_or(0.0, |(_, stress)| stress),
        mean: taken.mean,
        axial: 0.0,
        stress: taken.stress,
        stress_lower: 0.0,
        swing_bolt: taken.swing.map(|(bolt, _)| bolt),
    }
}

/// Results of the model for bolts whose preload in service lies below that
/// of the model by `shortage` in N: a bolt tightened beyond the yield point
/// loses preload under the first loading, Blatt 1, Eq. (166), which the
/// model with its elastic bolts does not follow. The clamp loads drop by it.
pub(super) fn after_yield(supplied: &Supplied, shortage: &[f64]) -> Supplied {
    let mut found = supplied.clone();
    found.clamp -= shortage.iter().sum::<f64>();
    let clamps = found.clamps.iter_mut().flatten();
    for (clamp, shortage) in clamps.zip(shortage) {
        let left = clamp.residual - shortage;
        if clamp.residual > 0.0 {
            clamp.slip *= left / clamp.residual;
        }
        clamp.residual = left;
    }
    found
}

/// Takes the results of the model for the type `kind`: the governing bolts
/// and the loads of every bolt. The model runs at the smallest preload in
/// service, so F_Mmin and F_Mmax follow from the clamp loads of the model;
/// without them R5 and R6 stay open (Blatt 2, 7.4, R5/R6).
pub(super) fn take_all(
    joint: &Joint,
    kind: usize,
    thread: &Thread,
    supplied: &Supplied,
    preload: &mut Preload,
) -> Result<(Taken, Loading), CalcError> {
    let fastener = &joint.fasteners[kind];
    let section = fastener.thread_section(thread);
    let section = [section.area(), section.bending_modulus()];
    let mut taken = take(joint, section, supplied)?;
    let alpha = fastener.tightening_factor;
    preload.governing = taken.bolt;
    preload.required_min = preload.permitted / alpha;
    preload.required_max = preload.permitted;
    taken.required = supplied
        .clamps
        .as_deref()
        .and_then(|clamps| require(joint, kind, clamps, preload, alpha));
    let loading = loading(&taken, supplied, joint.assembly.load_ratio);
    Ok((taken, loading))
}

/// Index and value of the smallest entry; none for no entry.
fn smallest(values: &[f64]) -> Option<(usize, f64)> {
    let pairs = values.iter().copied().enumerate();
    let pairs = pairs.filter(|(_, value)| value.is_finite());
    pairs.reduce(|found, next| if next.1 < found.1 { next } else { found })
}
