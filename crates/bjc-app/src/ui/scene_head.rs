// BoltJointCheck - crates/bjc-app/src/ui/scene_head.rs
// Countersunk head of a bolt in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The head is a frustum: from the largest actual head diameter at its top
//! face down to the transition diameter D_a over the head height k. Its top
//! face lies in the countersink, below the surface by the depth of the head
//! top of the cone.

use std::f64::consts::TAU;

use bjc_core::countersunk::Countersunk;
use bjc_core::fastener::Fastener;
use bjc_core::model::Bolt;

use super::solid::{Patch, Pillar, Solid, Tint, DOWNWARDS, UPWARDS};

const SIDES: usize = 40;

/// Solid of the countersunk head of `fastener` in the countersink whose
/// surface lies at the height `surface`, with the heights of its lower and
/// top face; none for other heads.
pub fn countersunk(
    bolt: &Bolt,
    fastener: &Fastener,
    surface: f64,
    fill: Tint,
) -> Option<(Solid, [f64; 2])> {
    let cone = fastener.cone()?;
    let head = fastener.countersunk.as_ref()?;
    let top = surface - cone.head_top;
    let low = top - head.head_height;
    Some((frustum(bolt, head, [low, top], fill), [low, top]))
}

/// Solid of the head between the heights `[low, top]`.
fn frustum(bolt: &Bolt, head: &Countersunk, [low, top]: [f64; 2], fill: Tint) -> Solid {
    let rim = |radius: f64| Pillar {
        x: bolt.x,
        z: bolt.z,
        radius,
        low,
        high: top,
        sides: SIDES,
    };
    let upper = rim(head.head_max / 2.0);
    let lower = rim((head.transition / 2.0).min(upper.radius));
    let slope = (head.angle / 2.0).to_radians();
    let mut patches = Vec::new();
    for index in 0..SIDES {
        let middle = TAU * (index as f64 + 0.5) / SIDES as f64;
        let [cos, sin] = [middle.cos(), middle.sin()];
        patches.push(Patch {
            points: vec![
                lower.corner(index, low),
                lower.corner(index + 1, low),
                upper.corner(index + 1, top),
                upper.corner(index, top),
            ],
            normal: [cos * slope.cos(), -slope.sin(), sin * slope.cos()],
            fill: Some(fill),
            outlined: false,
        });
    }
    for (shape, y, normal) in [(upper, top, UPWARDS), (lower, low, DOWNWARDS)] {
        patches.push(Patch {
            points: shape.rim(y),
            normal,
            fill: Some(fill),
            outlined: true,
        });
    }
    Solid {
        patches,
        center: [bolt.x, (low + top) / 2.0, bolt.z],
    }
}
