// BoltJointCheck - crates/bjc-app/src/ui/scene_groove.rs
// Ring groove in the upper face of a body in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Like a hole, the groove is drawn into the closed body: a dark ring of
//! its opening on the upper face, its outer and inner wall and its floor in
//! the shaded body colour, and outlines of both rims. An O-ring of the
//! norm lies in it (see `scene_oring`).

use bjc_core::model::Body;

use super::scene_bores::{inside, ring, OPENING_TINT};
use super::scene_oring;
use super::solid::{Patch, Pillar, Tint, UPWARDS};

/// Sides of the circles of a groove.
const SIDES: usize = 48;

fn outline(shape: &Pillar, y: f64) -> Patch {
    Patch {
        points: shape.rim(y),
        normal: UPWARDS,
        fill: None,
        outlined: true,
    }
}

/// Patches of the groove of the body, which fills the layer `layer`.
pub fn patches(body: &Body, layer: [f64; 2], fill: Tint) -> Vec<Patch> {
    let Some(groove) = body.groove else {
        return Vec::new();
    };
    let top = layer[1];
    let floor = top - groove.depth.clamp(0.0, layer[1] - layer[0]);
    let outer = Pillar {
        x: body.x,
        z: body.z,
        radius: groove.outer().max(0.0),
        low: floor,
        high: top,
        sides: SIDES,
    };
    let inner = outer.with_radius(groove.inner().max(0.0));
    let shade = inside(fill);
    let mut patches: Vec<Patch> = ring(&outer, inner.radius, top, OPENING_TINT).collect();
    patches.extend(outer.wall(shade, false, -1.0));
    patches.extend(inner.wall(shade, false, 1.0));
    patches.extend(ring(&outer, inner.radius, floor, shade));
    patches.push(outline(&outer, top));
    patches.push(outline(&inner, top));
    patches.extend(scene_oring::patches(&groove, [body.x, body.z], top));
    patches
}
