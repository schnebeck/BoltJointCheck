// BoltJointCheck - crates/bjc-core/src/calc/single/bearing.rs
// Surface pressure in the bearing surfaces of head, nut and washers.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, calculation step R10 and section 5.5.4.
//!
//! Every surface that passes the preload on is checked: head and nut on the
//! clamped part or on their washer, and each washer on the clamped part. A
//! standard washer spreads the pressure to the diameter d_Wa of Eq. (194),
//! which cannot exceed the outside diameter of the washer.
//!
//! A countersunk head bears on the cone of its countersink. Its pressure
//! is taken on the bearing ring projected on the plane across the axis,
//! pi/4 (d_k^2 - D_i^2), an assumption outside VDI 2230.

use crate::calc::CalcError;
use crate::data::thread::circle_area;
use crate::fastener::Fastener;
use crate::fittings::Washer;
use crate::model::{Body, Joint};

/// Growth of the loaded diameter per thickness of a washer, Eq. (194).
const WASHER_SPREAD: f64 = 1.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    HeadOnPart,
    HeadInCountersink,
    HeadOnWasher,
    HeadWasherOnPart,
    NutOnPart,
    NutOnWasher,
    NutWasherOnPart,
}

impl Face {
    /// Name of the surface in the localization file.
    pub fn key(self) -> &'static str {
        match self {
            Face::HeadOnPart => "face.head_part",
            Face::HeadInCountersink => "face.head_countersink",
            Face::HeadOnWasher => "face.head_washer",
            Face::HeadWasherOnPart => "face.head_washer_part",
            Face::NutOnPart => "face.nut_part",
            Face::NutOnWasher => "face.nut_washer",
            Face::NutWasherOnPart => "face.nut_washer_part",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bearing {
    pub face: Face,
    /// Bearing area A_p.
    pub area: f64,
    /// Limiting surface pressure p_G of the softer partner.
    pub limit: f64,
    /// Surface pressure p_Mmax in the assembled state, (R10/1).
    pub pressure_assembly: f64,
    /// Surface pressure p_Bmax in the working state, (R10/2).
    pub pressure_working: f64,
    /// Safety S_p, (R10/4).
    pub safety: f64,
}

/// Surfaces of one side: the faces without washer, on the washer and of the
/// washer on the part, each with its area and limiting pressure.
fn side(
    hole: f64,
    bearing_diameter: f64,
    washer: Option<&Washer>,
    part_limit: f64,
    faces: [Face; 3],
) -> Vec<(Face, f64, f64)> {
    let ring = |outer: f64, inner: f64| circle_area(outer) - circle_area(inner);
    let Some(washer) = washer else {
        let area = ring(bearing_diameter, hole);
        return vec![(faces[0], area, part_limit)];
    };
    let on_washer = ring(bearing_diameter.min(washer.outer), washer.inner);
    let spread = bearing_diameter + WASHER_SPREAD * washer.thickness;
    let on_part = ring(spread.min(washer.outer), hole.max(washer.inner));
    vec![
        (faces[1], on_washer, washer.limit_pressure),
        (faces[2], on_part, part_limit),
    ]
}

/// All bearing surfaces of a bolting point of the type `fastener` under the
/// assembly preload `preload`, (R10/1), and the largest force on the
/// bearing in service `bolt_load`, (R10/2).
pub fn bearings(
    joint: &Joint,
    fastener: &Fastener,
    preload: f64,
    bolt_load: f64,
) -> Result<Vec<Bearing>, CalcError> {
    let kind = joint.assembly.joint_kind;
    let hole = fastener.bearing_inner();
    // The head bears on the last body, the nut on the first one.
    let limit = |body: Option<&Body>| body.map(|body| body.material.limit_pressure);
    let head_limit = limit(joint.bodies.last()).ok_or(CalcError::BearingArea)?;
    let nut_limit = limit(joint.bodies.first()).ok_or(CalcError::BearingArea)?;
    let head_faces = [Face::HeadOnPart, Face::HeadOnWasher, Face::HeadWasherOnPart];
    let nut_faces = [Face::NutOnPart, Face::NutOnWasher, Face::NutWasherOnPart];
    let head_washer = fastener.washer_head.as_ref();
    let head = fastener.head_diameter;
    let mut surfaces = match fastener.cone() {
        Some(cone) => {
            let area = cone.projected_area();
            vec![(Face::HeadInCountersink, area, head_limit)]
        }
        None => side(hole, head, head_washer, head_limit, head_faces),
    };
    if kind.has_nut() {
        let diameter = fastener.nut.bearing_diameter;
        let washer = fastener.nut_washer(kind);
        surfaces.extend(side(hole, diameter, washer, nut_limit, nut_faces));
    }
    if surfaces.iter().any(|surface| surface.1 <= 0.0) {
        return Err(CalcError::BearingArea);
    }
    let bearing = |(face, area, limit): (Face, f64, f64)| {
        let pressure_assembly = preload / area;
        let pressure_working = bolt_load / area;
        Bearing {
            face,
            area,
            limit,
            pressure_assembly,
            pressure_working,
            safety: limit / pressure_assembly.max(pressure_working),
        }
    };
    Ok(surfaces.into_iter().map(bearing).collect())
}

fn less_safe<'a>(best: &'a Bearing, item: &'a Bearing) -> &'a Bearing {
    if item.safety < best.safety {
        item
    } else {
        best
    }
}

/// The surface with the smallest safety; `bearings` holds at least one.
pub fn governing(bearings: &[Bearing]) -> &Bearing {
    bearings.iter().fold(&bearings[0], less_safe)
}
