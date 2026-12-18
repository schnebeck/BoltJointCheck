// MCalc - crates/mcalc-app/src/ui/scene_bores.rs
// Bolt holes, counterbores and countersinks of the bodies in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The bodies stay closed translucent solids; a hole is drawn into them
//! instead of cut out. It adds the wall of the bore, whose normals point to
//! the axis, in a shaded body colour, and a dark disc on every face it
//! opens in. A counterbore adds
//! its own wall, a dark disc of its diameter on the upper face, an outline
//! of its rim and its floor, a ring about the hole below. A countersink
//! adds its cone from the rim at the surface down to the hole, a dark disc
//! of its diameter and an outline of its rim. A chamfer d_ha at the hole
//! under the head, and under the nut of a through-bolt joint, is a cone of
//! 45 degrees from d_ha at the face down to the hole. The patches follow
//! the faces of the body, so the painter lays each opening over its face.
//!
//! Every bolt whose axis lies in the material of a body passes through it.
//! A through hole has the diameter d_h of the fastener type. In a tapped
//! joint the first body carries the thread; its hole has the nominal
//! diameter d and runs through the body like the shank in the view. The
//! counterbore and the countersink sit in the last body.

use std::f64::consts::TAU;

use mcalc_core::assembly::JointKind;
use mcalc_core::countersunk::Cone;
use mcalc_core::fastener::Fastener;
use mcalc_core::geometry::edge_distance;
use mcalc_core::model::{Bolt, Joint};

use super::solid::{Patch, Pillar, Tint, DOWNWARDS, UPWARDS};

pub const HOLE_SIDES: usize = 16;
/// Colour of an opening: the dark of the bore seen through its mouth.
pub(super) const OPENING_TINT: Tint = [22, 26, 34, 150];
/// Share of the body colour that the walls and floors inside a hole keep,
/// which lie in the shade of the face around them.
const INSIDE_SHARE: f32 = 0.6;

pub(super) fn inside(fill: Tint) -> Tint {
    let [red, green, blue, opacity] = fill;
    let dim = |channel: u8| (f32::from(channel) * INSIDE_SHARE) as u8;
    [dim(red), dim(green), dim(blue), opacity]
}

/// Flat face of the pillar's cross-section at height `y`.
fn disc(shape: &Pillar, y: f64, normal: [f64; 3], fill: Tint) -> Patch {
    Patch {
        points: shape.rim(y),
        normal,
        fill: Some(fill),
        outlined: false,
    }
}

/// Ring between the outside of `shape` and the radius `inner` at height
/// `y`, laid out as one strip per side because the ring is not convex.
pub(super) fn ring(
    shape: &Pillar,
    inner: f64,
    y: f64,
    fill: Tint,
) -> impl Iterator<Item = Patch> + '_ {
    let hole = shape.with_radius(inner);
    (0..shape.sides).map(move |index| Patch {
        points: vec![
            shape.corner(index, y),
            shape.corner(index + 1, y),
            hole.corner(index + 1, y),
            hole.corner(index, y),
        ],
        normal: UPWARDS,
        fill: Some(fill),
        outlined: false,
    })
}

fn bore(bolt: &Bolt, radius: f64, low: f64, high: f64) -> Pillar {
    Pillar {
        x: bolt.x,
        z: bolt.z,
        radius,
        low,
        high,
        sides: HOLE_SIDES,
    }
}

/// Hole with a counterbore of the given diameter and depth at its top.
fn counterbored(hole: &Pillar, diameter: f64, depth: f64, fill: Tint, patches: &mut Vec<Patch>) {
    let floor = hole.high - depth.clamp(0.0, hole.high - hole.low);
    let recess = Pillar {
        radius: (diameter / 2.0).max(hole.radius),
        low: floor,
        ..*hole
    };
    let below = Pillar {
        high: floor,
        ..*hole
    };
    patches.push(disc(&recess, recess.high, UPWARDS, OPENING_TINT));
    patches.push(disc(&below, below.low, DOWNWARDS, OPENING_TINT));
    patches.extend(below.wall(fill, false, -1.0));
    patches.extend(recess.wall(fill, false, -1.0));
    patches.extend(ring(&recess, hole.radius, floor, fill));
    patches.push(rim_line(&recess, recess.high));
}

/// The cone of a hole from the radius of `hole` at the height `narrow` to
/// the radius of `mouth` at the height `wide`, with normals into the hole.
fn funnel(hole: &Pillar, narrow: f64, mouth: &Pillar, wide: f64, fill: Tint) -> Vec<Patch> {
    let rise = wide - narrow;
    let spread = mouth.radius - hole.radius;
    let length = rise.hypot(spread).max(1e-12);
    let [across, along] = [rise.abs() / length, rise.signum() * spread / length];
    (0..hole.sides)
        .map(|index| {
            let middle = TAU * (index as f64 + 0.5) / hole.sides as f64;
            let [cos, sin] = [middle.cos(), middle.sin()];
            Patch {
                points: vec![
                    hole.corner(index, narrow),
                    hole.corner(index + 1, narrow),
                    mouth.corner(index + 1, wide),
                    mouth.corner(index, wide),
                ],
                normal: [-cos * across, along, -sin * across],
                fill: Some(fill),
                outlined: false,
            }
        })
        .collect()
}

fn rim_line(shape: &Pillar, y: f64) -> Patch {
    Patch {
        points: shape.rim(y),
        normal: UPWARDS,
        fill: None,
        outlined: true,
    }
}

/// Hole with the cone of a countersink at its top: from the countersink
/// diameter at the surface down to the hole.
fn countersunk(hole: &Pillar, cone: &Cone, fill: Tint, patches: &mut Vec<Patch>) {
    let bottom = hole.high - cone.depth().clamp(0.0, hole.high - hole.low);
    let mouth = hole.with_radius(cone.top.max(hole.radius));
    let below = Pillar {
        high: bottom,
        ..*hole
    };
    patches.push(disc(&mouth, hole.high, UPWARDS, OPENING_TINT));
    patches.push(disc(&below, below.low, DOWNWARDS, OPENING_TINT));
    patches.extend(below.wall(fill, false, -1.0));
    patches.extend(funnel(hole, bottom, &mouth, hole.high, fill));
    patches.push(rim_line(&mouth, hole.high));
}

/// Plain hole with a chamfer of 45 degrees at the upper face, the lower
/// face or both, each given by the radius at the face.
fn chamfered(
    hole: &Pillar,
    [lower, upper]: [Option<f64>; 2],
    fill: Tint,
    patches: &mut Vec<Patch>,
) {
    let depth = |radius: f64| (radius - hole.radius).clamp(0.0, (hole.high - hole.low) / 2.0);
    let low = hole.low + lower.map_or(0.0, depth);
    let high = hole.high - upper.map_or(0.0, depth);
    let straight = Pillar { low, high, ..*hole };
    patches.extend(straight.wall(fill, false, -1.0));
    for (radius, face, edge, normal) in [
        (upper, hole.high, high, UPWARDS),
        (lower, hole.low, low, DOWNWARDS),
    ] {
        let mouth = hole.with_radius(radius.unwrap_or(hole.radius).max(hole.radius));
        patches.push(disc(&mouth, face, normal, OPENING_TINT));
        if radius.is_some() {
            patches.extend(funnel(hole, edge, &mouth, face, fill));
            patches.push(rim_line(&mouth, face));
        }
    }
}

/// Patches of the holes in body `index`, which fills the layer `layer`.
pub fn patches(joint: &Joint, index: usize, layer: [f64; 2], fill: Tint) -> Vec<Patch> {
    let Some(body) = joint.bodies.get(index) else {
        return Vec::new();
    };
    let example = Fastener::example();
    let thread = joint.assembly.joint_kind == JointKind::Tapped && index == 0;
    let last = index + 1 == joint.bodies.len();
    let mut patches = Vec::new();
    for bolt in joint.bolts() {
        if edge_distance(body, bolt.x, bolt.z) <= 0.0 {
            continue;
        }
        let fastener = joint.fasteners.get(bolt.fastener).unwrap_or(&example);
        let diameter = if thread {
            bolt.diameter
        } else {
            fastener.hole_diameter.max(bolt.diameter)
        };
        let hole = bore(&bolt, diameter / 2.0, layer[0], layer[1]);
        let shade = inside(fill);
        match (fastener.cone(), fastener.counterbore) {
            (Some(cone), _) if last && !thread => countersunk(&hole, &cone, shade, &mut patches),
            (None, Some(recess)) if last && !thread => {
                counterbored(&hole, recess.diameter, recess.depth, shade, &mut patches)
            }
            _ => {
                let chamfer = fastener.chamfer.map(|diameter| diameter / 2.0);
                let first = index == 0 && joint.assembly.joint_kind == JointKind::Through;
                let ends = [chamfer.filter(|_| first), chamfer.filter(|_| last)];
                chamfered(&hole, ends, shade, &mut patches)
            }
        }
    }
    patches
}
