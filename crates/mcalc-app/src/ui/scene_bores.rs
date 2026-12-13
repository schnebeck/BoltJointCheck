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
//! of its diameter and an outline of its rim. The patches follow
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

/// Plain hole from the lower to the upper face of the body.
fn through(hole: &Pillar, fill: Tint, patches: &mut Vec<Patch>) {
    patches.push(disc(hole, hole.high, UPWARDS, OPENING_TINT));
    patches.push(disc(hole, hole.low, DOWNWARDS, OPENING_TINT));
    patches.extend(hole.wall(fill, false, -1.0));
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
    patches.push(Patch {
        points: recess.rim(recess.high),
        normal: UPWARDS,
        fill: None,
        outlined: true,
    });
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
    let slope = cone.tangent.atan();
    for index in 0..hole.sides {
        let middle = TAU * (index as f64 + 0.5) / hole.sides as f64;
        let [cos, sin] = [middle.cos(), middle.sin()];
        patches.push(Patch {
            points: vec![
                hole.corner(index, bottom),
                hole.corner(index + 1, bottom),
                mouth.corner(index + 1, hole.high),
                mouth.corner(index, hole.high),
            ],
            normal: [-cos * slope.cos(), slope.sin(), -sin * slope.cos()],
            fill: Some(fill),
            outlined: false,
        });
    }
    patches.push(Patch {
        points: mouth.rim(hole.high),
        normal: UPWARDS,
        fill: None,
        outlined: true,
    });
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
            _ => through(&hole, shade, &mut patches),
        }
    }
    patches
}
