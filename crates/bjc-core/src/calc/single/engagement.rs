// BoltJointCheck - crates/bjc-core/src/calc/single/engagement.rs
// Length of thread engagement of a tapped thread joint, step R11.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, section 5.5.5, Eq. (195) to (213).
//!
//! The strength ratio R_S of Eq. (199) tells which thread strips: below 1
//! the internal thread, Eq. (210), otherwise the bolt thread, Eq. (213).
//! Both use the limits of size of the pairing 6g with 6H and the largest
//! tensile strength of the bolt, R_m,max = 1.2 R_m,min. The shear area of
//! the bolt thread runs around D_1 as in Eq. (198); Eq. (213) prints d_min
//! in this place, which gives the smaller length.
//!
//! The thread has to carry the breaking force R_m,max A_S of the bolt. For
//! a hollow bolt the guideline sets this force to F_Mzul, example B3, and
//! calls the result an estimate that a test has to confirm.
//!
//! At its operating temperature the body counts with its strengths there,
//! the bolt with those of room temperature: it then breaks at the largest
//! load, which asks for the longest engagement. While the strengths of the
//! body at that temperature are not known, `unproven_shear` names the ones
//! it needs.

use std::f64::consts::PI;

use super::equations::{strength_ratio, thread_overlap};
use crate::calc::CalcError;
use crate::data::strength;
use crate::data::thread::Thread;
use crate::data::tolerance;
use crate::geometry::edge_distance;
use crate::hot_body::is_hot;
use crate::model::Joint;

/// Largest tensile strength of the bolt over the minimum one.
const STRENGTH_SCATTER: f64 = 1.2;
/// Supplement m_Zu for the threads without full contact, in pitches.
const SUPPLEMENT_PITCHES: f64 = 2.0;
/// Range of s / d in which Eq. (201) gives C_1; above it C_1 is 1.
const MATERIAL_RANGE: [f64; 2] = [1.4, 1.9];
/// Halvings of the search for the least strength; they leave an error
/// below one part in ten thousand.
const HALVINGS: usize = 14;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Engagement {
    /// Strength ratio R_S, Eq. (199).
    pub strength_ratio: f64,
    /// Substitutional diameter s of the material around the internal
    /// thread over d.
    pub material_ratio: f64,
    /// Correction factor C_1, Eq. (201); none below the range of s / d.
    pub widening: Option<f64>,
    /// Correction factor C_3, Eq. (202) to (204), or C_2, Eq. (211) and
    /// (212), of the thread that strips.
    pub bending: f64,
    /// Required effective length m_eff,min; none without C_1.
    pub required: Option<f64>,
    /// Effective length m_eff that the bolt offers: the engaged length less
    /// the supplement m_Zu.
    pub available: f64,
}

impl Engagement {
    /// True if the internal thread strips first, R_S < 1.
    pub fn internal_critical(&self) -> bool {
        self.strength_ratio < 1.0
    }

    pub fn fulfilled(&self) -> bool {
        self.required
            .is_some_and(|required| self.available >= required)
    }
}

/// Factor P / 2 + (a - b) tan 30 of the shear areas, Eq. (197) and (198).
fn overlap(thread: &Thread, outer: f64, inner: f64) -> f64 {
    thread_overlap(thread.pitch, outer, inner)
}

fn widening_factor(ratio: f64) -> Option<f64> {
    if ratio > MATERIAL_RANGE[1] {
        return Some(1.0);
    }
    (ratio >= MATERIAL_RANGE[0]).then_some(3.8 * ratio - ratio * ratio - 2.61)
}

/// C_3 for a critical internal thread.
fn internal_factor(strength_ratio: f64) -> f64 {
    let r = strength_ratio.max(0.4);
    if r >= 1.0 {
        return 0.897;
    }
    0.728 + 1.769 * r - 2.896 * r * r + 1.296 * r.powi(3)
}

/// C_2 for a critical bolt thread.
fn bolt_factor(strength_ratio: f64) -> f64 {
    let r = strength_ratio;
    if r >= 2.2 {
        return 1.187;
    }
    5.594 - 13.682 * r + 14.107 * r * r - 6.057 * r.powi(3) + 0.9353 * r.powi(4)
}

/// For the bolts of the type `kind`: twice the smallest distance of a bolt
/// axis from the edge of the body with the internal thread, and no more than
/// the smallest distance to the axis of any other bolt.
fn material_diameter(joint: &Joint, kind: usize) -> f64 {
    let body = &joint.bodies[0];
    let bolts = &joint.bolts();
    let mut diameter = f64::INFINITY;
    for (index, bolt) in bolts.iter().enumerate() {
        if bolt.fastener != kind {
            continue;
        }
        diameter = diameter.min(2.0 * edge_distance(body, bolt.x, bolt.z));
        for (place, other) in bolts.iter().enumerate() {
            if place != index {
                diameter = diameter.min((bolt.x - other.x).hypot(bolt.z - other.z));
            }
        }
    }
    diameter
}

/// Engagement of the bolts of the fastener type `kind`, which the joint
/// holds, in the assembled state or in service, whichever asks for more.
/// `values` are l_K and F_Mzul. The joint is a tapped thread joint with a
/// first body and at least one bolt of the type.
pub fn engagement(
    joint: &Joint,
    kind: usize,
    thread: &Thread,
    values: [f64; 2],
) -> Result<Engagement, CalcError> {
    let body = &joint.bodies[0];
    let cold = [body.material.tensile_strength, body.material.shear_strength];
    let hot = body.working_thread_strength().unwrap_or(cold);
    let least = [cold[0].min(hot[0]), cold[1].min(hot[1])];
    with_strengths(joint, kind, thread, values, least)
}

/// Least shear strength tau_B that the hot body needs while its strengths
/// at the operating temperature are not known, with R_m lower in the same
/// proportion; none where they are known or the thread fails without them.
pub fn unproven_shear(
    joint: &Joint,
    kind: usize,
    thread: &Thread,
    values: [f64; 2],
) -> Option<f64> {
    let body = joint.bodies.first()?;
    if !is_hot(body.temperature) || body.working_thread_strength().is_some() {
        return None;
    }
    let [tensile, shear] = [body.material.tensile_strength, body.material.shear_strength];
    let holds = |share: f64| {
        let strengths = [share * tensile, share * shear];
        let found = with_strengths(joint, kind, thread, values, strengths);
        found.is_ok_and(|found| found.fulfilled())
    };
    if !holds(1.0) {
        return None;
    }
    let mut range = [0.0, 1.0];
    for _ in 0..HALVINGS {
        let middle = (range[0] + range[1]) / 2.0;
        range[usize::from(holds(middle))] = middle;
    }
    Some(range[1] * shear)
}

/// Engagement with R_m and tau_B of the body with the internal thread.
fn with_strengths(
    joint: &Joint,
    kind: usize,
    thread: &Thread,
    [clamp_length, permitted]: [f64; 2],
    [tensile_strength, shear_strength]: [f64; 2],
) -> Result<Engagement, CalcError> {
    let fastener = &joint.fasteners[kind];
    let below = fastener.length_below_bearing() - clamp_length;
    let engaged = below.min(joint.bodies[0].thickness);
    if engaged <= 0.0 {
        return Err(CalcError::BoltLength);
    }
    let limits = tolerance::limits(thread).ok_or(CalcError::ThreadTolerance)?;
    let bolt_strength = strength::tensile_strength(fastener.strength, thread.d);
    let internal_minor = tolerance::internal_minor(thread);
    let strength_ratio = strength_ratio(
        thread.d,
        thread.d2,
        internal_minor,
        thread.pitch,
        tensile_strength,
        bolt_strength,
    );
    let material_ratio = material_diameter(joint, kind) / thread.d;
    let widening = widening_factor(material_ratio);
    let breaking_load = match fastener.bore {
        Some(_) => permitted,
        None => STRENGTH_SCATTER * bolt_strength * thread.stress_area(),
    };
    // Stripping load per length of engagement without C_1.
    let (bending, grip) = if strength_ratio < 1.0 {
        let shear =
            overlap(thread, limits.major_min, limits.internal_pitch_max) * PI * limits.major_min
                / thread.pitch;
        (internal_factor(strength_ratio), shear_strength * shear)
    } else {
        let shear = overlap(thread, limits.pitch_min, limits.internal_minor_max)
            * PI
            * limits.internal_minor_max
            / thread.pitch;
        let bolt_shear = strength::shear_ratio(fastener.strength) * bolt_strength;
        (bolt_factor(strength_ratio), bolt_shear * shear)
    };
    Ok(Engagement {
        strength_ratio,
        material_ratio,
        widening,
        bending,
        required: widening.map(|widening| breaking_load / (widening * bending * grip)),
        available: engaged - SUPPLEMENT_PITCHES * thread.pitch,
    })
}
