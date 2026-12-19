// BoltJointCheck - crates/bjc-core/src/calc/bedded.rs
// Axial bolt loads of a bolt row as an elastically bedded bending beam.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 2:2014-12, section 6.4.5, Eq. (48) to (57).
//!
//! The clamped beam rests on an elastic bedding that stands for the bolted
//! interface. The shear force Q(x) of the beam gives the share of every bolt:
//! F_Ai = Q(x_i) - Q(x_i-1) with x_i = i * t.
//!
//! Eq. (54) is used with a minus sign between the two products of its second
//! term. Only then Eq. (53) meets the boundary conditions Q(l) = F_B and
//! M(l) = M_B of the solution M(x) = A_1 sin sinh - A_2 (sin cosh - cos sinh),
//! and the bolt loads add up to F_B.
//!
//! A through-bolt joint that is mirror-symmetric to the interface shares
//! the loads like a tapped thread joint. In a point-symmetric one, 6.4.5.2,
//! the lower part carries the force at the other end of the row with the
//! same sign for the beam, and the moment with the opposite sign. Every
//! bolt then carries the mean of its loads from the upper and from the
//! lower beam, which has the section of the upper one. The offset moment
//! of the two lines of action is neglected, as in the guideline.

use std::f64::consts::PI;

use super::bedded_row::{end_loads, row, section, Row};
use super::single::resilience::clamp_length;
use super::{fasteners_in_use, CalcError};
use crate::assembly::JointKind;
use crate::model::Joint;

/// Range of the length ratio in which the constants are computed reliably.
const LAMBDA_RANGE: [f64; 2] = [0.01, 300.0];

/// Behaviour of the beam by its length ratio lambda, section 6.4.5.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stiffness {
    /// lambda < pi / 4: the beam hardly bends.
    Rigid,
    /// pi / 4 <= lambda <= pi: the range the guideline aims at.
    Bending,
    /// lambda > pi: the beam bends in waves like a sheet.
    Wavy,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BeddedBeam {
    pub row: Row,
    /// Width b and height h of the beam.
    pub width: f64,
    pub height: f64,
    /// Second moment of area I = b h^3 / 12.
    pub inertia: f64,
    /// Bedding height h_F and its recommended range.
    pub bedding_height: f64,
    pub bedding_range: [f64; 2],
    /// Bedding modulus B = E / h_F, Eq. (52).
    pub bedding: f64,
    /// Characteristic length l_0, Eq. (49).
    pub elastic_length: f64,
    /// Length ratio lambda = l / l_0, Eq. (56).
    pub lambda: f64,
    /// Force F_B and moment M_B at the loaded end.
    pub end_force: f64,
    pub end_moment: f64,
    constants: [f64; 2],
    /// Axial load F_Ai of every bolt in the order of the row, Eq. (57).
    pub loads: Vec<f64>,
    /// Axial loads of a rigid beam on the same bolts, for comparison.
    pub rigid_loads: Vec<f64>,
}

impl BeddedBeam {
    pub fn stiffness(&self) -> Stiffness {
        if self.lambda < PI / 4.0 {
            Stiffness::Rigid
        } else if self.lambda <= PI {
            Stiffness::Bending
        } else {
            Stiffness::Wavy
        }
    }

    /// Shear force Q(x) of the beam, Eq. (53).
    pub fn shear(&self, x: f64) -> f64 {
        self.shear_with(x, self.constants)
    }

    fn shear_with(&self, x: f64, [a1, a2]: [f64; 2]) -> f64 {
        let argument = x / self.elastic_length;
        let (sin, cos) = argument.sin_cos();
        let (sinh, cosh) = (argument.sinh(), argument.cosh());
        (a1 * (sin * cosh + cos * sinh) - 2.0 * a2 * sin * sinh) / self.elastic_length
    }
}

/// Constants A_1 and A_2, Eq. (54) and (55).
fn constants(lambda: f64, elastic_length: f64, force: f64, moment: f64) -> [f64; 2] {
    let (sin, cos) = lambda.sin_cos();
    let (sinh, cosh) = (lambda.sinh(), lambda.cosh());
    // cosh 2 lambda + cos 2 lambda - 2, written without cancellation of
    // large terms.
    let denominator = 2.0 * (sinh * sinh - sin * sin);
    let lever = elastic_length * force;
    let a1 = (4.0 * sin * sinh * moment - 2.0 * (sin * cosh - cos * sinh) * lever) / denominator;
    let a2 = (2.0 * (sin * cosh + cos * sinh) * moment - 2.0 * sin * sinh * lever) / denominator;
    [a1, a2]
}

/// Loads of a rigid beam: the end loads spread by the lever arms of the
/// bolts about the middle of the row.
fn rigid_loads(row: &Row, force: f64, moment: f64) -> Vec<f64> {
    let count = row.order.len();
    let arm = |step: usize| (step as f64 + 0.5) * row.pitch - row.length() / 2.0;
    let arms_squared: f64 = (0..count).map(|step| arm(step).powi(2)).sum();
    let about_middle = force * row.length() / 2.0 - moment;
    (0..count)
        .map(|step| force / count as f64 + about_middle * arm(step) / arms_squared)
        .collect()
}

pub fn distribute(joint: &Joint) -> Result<BeddedBeam, CalcError> {
    let row = row(joint)?;
    let [width, height] = section(joint, &row)?;
    let assembly = &joint.assembly;
    // The clamp length of the row is that of its one fastener type.
    let &[kind] = fasteners_in_use(joint)?.as_slice() else {
        return Err(CalcError::MixedFasteners);
    };
    let fastener = &joint.fasteners[kind];
    let bedding_height = assembly.bedding_height;
    // The beam is the last body; its modulus also stands for the bedding.
    let modulus = joint
        .bodies
        .last()
        .map_or(0.0, |body| body.material.modulus);
    if bedding_height <= 0.0 || modulus <= 0.0 {
        return Err(CalcError::BeddingRange);
    }
    let inertia = width * height.powi(3) / 12.0;
    let bedding = modulus / bedding_height;
    let stiffness = 4.0 * modulus * inertia;
    let elastic_length = (stiffness / (bedding * width)).powf(0.25);
    let lambda = row.length() / elastic_length;
    if !(LAMBDA_RANGE[0]..=LAMBDA_RANGE[1]).contains(&lambda) {
        return Err(CalcError::BeddingRange);
    }
    let [end_force, end_moment] = end_loads(joint, &row)?;
    // Recommended: w * l_K / 4 <= h_F <= w * l_K / 2.
    let reach = assembly.joint_kind.coefficient() * clamp_length(joint, fastener);
    let mut beam = BeddedBeam {
        width,
        height,
        inertia,
        bedding_height,
        bedding_range: [reach / 4.0, reach / 2.0],
        bedding,
        elastic_length,
        lambda,
        end_force,
        end_moment,
        constants: constants(lambda, elastic_length, end_force, end_moment),
        loads: Vec::new(),
        rigid_loads: rigid_loads(&row, end_force, end_moment),
        row,
    };
    beam.loads = bolt_loads(&beam, beam.constants);
    if assembly.point_symmetric && assembly.joint_kind == JointKind::Through {
        let lower = constants(lambda, elastic_length, end_force, -end_moment);
        beam.loads = mean_with_mirror(&beam.loads, &bolt_loads(&beam, lower));
        let rigid_lower = rigid_loads(&beam.row, end_force, -end_moment);
        beam.rigid_loads = mean_with_mirror(&beam.rigid_loads, &rigid_lower);
    }
    Ok(beam)
}

/// F_Ai = Q(x_i) - Q(x_i-1) of the beam with the constants `constants`,
/// Eq. (57).
fn bolt_loads(beam: &BeddedBeam, constants: [f64; 2]) -> Vec<f64> {
    let shear_at = |step: usize| beam.shear_with(step as f64 * beam.row.pitch, constants);
    (1..=beam.row.order.len())
        .map(|step| shear_at(step) - shear_at(step - 1))
        .collect()
}

/// Mean of the loads of the upper part and of the lower part, whose row
/// is counted from the other end.
fn mean_with_mirror(upper: &[f64], lower: &[f64]) -> Vec<f64> {
    upper
        .iter()
        .zip(lower.iter().rev())
        .map(|(top, bottom)| 0.5 * (top + bottom))
        .collect()
}
