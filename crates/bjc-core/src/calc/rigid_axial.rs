// BoltJointCheck - crates/bjc-core/src/calc/rigid_axial.rs
// Axial loads of the bolts from the loads on the array.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 2:2014-12, Eq. (19) about the centroid of the array and
//! Eq. (23) about the edge of the interface; see `rigid`.

use super::rigid::Resultant;
use super::CalcError;
use crate::geometry::lowest_along;
use crate::model::Joint;

/// Share below which a second moment of the array counts as zero.
const DEGENERATE: f64 = 1e-9;
/// Share F_AM / F_A of the plate moment under internal pressure, Eq. (44).
const PLATE_SHARE: f64 = 0.25;
/// Share of the acting moment below which a component counts as zero.
const NEGLIGIBLE: f64 = 1e-6;

/// Axial force of every bolt under the loads `total`.
pub(super) fn axial_loads(
    joint: &Joint,
    offsets: &[[f64; 2]],
    total: &Resultant,
) -> Result<Vec<f64>, CalcError> {
    let (slope, shift) = match joint.assembly.tilt_edge {
        true => edge_slope(joint, offsets, total)?,
        false => (axial_slope(offsets, total)?, 0.0),
    };
    let even = (total.force[1] + PLATE_SHARE * total.plate_force) / offsets.len() as f64;
    let load = |offset: &[f64; 2]| even + shift + slope[0] * offset[0] + slope[1] * offset[1];
    Ok(offsets.iter().map(load).collect())
}

/// Gradient of the axial force over x and z caused by the moments about z and x.
///
/// Equilibrium demands sum(x * F_A) = M_z and sum(z * F_A) = -M_x. In the
/// principal axes this is Eq. (19). A bolt row carries the moment about the
/// axis normal to it and rejects the moment about its own line.
fn axial_slope(offsets: &[[f64; 2]], total: &Resultant) -> Result<[f64; 2], CalcError> {
    let sxx: f64 = offsets.iter().map(|o| o[0] * o[0]).sum();
    let szz: f64 = offsets.iter().map(|o| o[1] * o[1]).sum();
    let sxz: f64 = offsets.iter().map(|o| o[0] * o[1]).sum();
    let demand = [total.moment[2], -total.moment[0]];
    let angle = 0.5 * (2.0 * sxz).atan2(sxx - szz);
    let (sin, cos) = angle.sin_cos();
    let axes = [[cos, sin], [-sin, cos]];
    let second_moments = [
        sxx * cos * cos + 2.0 * sxz * sin * cos + szz * sin * sin,
        sxx * sin * sin - 2.0 * sxz * sin * cos + szz * cos * cos,
    ];
    let limit = DEGENERATE * (sxx + szz);
    let mut slope = [0.0; 2];
    for (axis, second_moment) in axes.iter().zip(second_moments) {
        let component = demand[0] * axis[0] + demand[1] * axis[1];
        if second_moment > limit {
            slope[0] += component / second_moment * axis[0];
            slope[1] += component / second_moment * axis[1];
        } else if component.abs() > NEGLIGIBLE * moment_scale(total) {
            return Err(CalcError::TiltNotCarried);
        }
    }
    Ok(slope)
}

/// Gradient of the axial force over x and z and its value in S when the
/// bending moment turns about the edge of the interface, Eq. (23). The
/// force grows along g = (M_z, -M_x) / |M| from the edge on the pressed
/// side, where g . p is least.
fn edge_slope(
    joint: &Joint,
    offsets: &[[f64; 2]],
    total: &Resultant,
) -> Result<([f64; 2], f64), CalcError> {
    let demand = [total.moment[2], -total.moment[0]];
    let size = demand[0].hypot(demand[1]);
    if size <= NEGLIGIBLE * moment_scale(total) {
        return Ok(([0.0; 2], 0.0));
    }
    let direction = demand.map(|component| component / size);
    let bodies = joint.bodies.iter().take(2);
    let edge = bodies
        .map(|body| lowest_along(body, direction))
        .fold(f64::MIN, f64::max);
    let centre = direction[0] * total.centroid[0] + direction[1] * total.centroid[1];
    let distances = offsets
        .iter()
        .map(|o| direction[0] * o[0] + direction[1] * o[1] + centre - edge);
    let squares: f64 = distances.map(|distance| distance * distance).sum();
    if squares <= 0.0 {
        return Err(CalcError::TiltNotCarried);
    }
    let rate = size / squares;
    Ok((
        direction.map(|component| rate * component),
        rate * (centre - edge),
    ))
}

/// Reference size of the acting moments; never zero.
fn moment_scale(total: &Resultant) -> f64 {
    let squares: f64 = total.moment.iter().map(|m| m * m).sum();
    1.0 + squares.sqrt()
}
