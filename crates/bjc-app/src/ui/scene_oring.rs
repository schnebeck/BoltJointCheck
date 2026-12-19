// BoltJointCheck - crates/bjc-app/src/ui/scene_oring.rs
// The O-ring in its groove in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The ring lies installed: the body above closes the groove, so its cord
//! is pressed to the depth of the groove. Its section is an ellipse of
//! the area of the cord, as high as the groove is deep and at most as wide
//! as the groove, about the centre line of the groove. A cord thinner than
//! the groove depth keeps its round section and lies on the floor.

use std::f64::consts::TAU;

use bjc_core::groove::Groove;

use super::solid::{Patch, Tint};

const RING_TINT: Tint = [168, 72, 56, 255];
/// Sides around the axis and around the section.
const AROUND: usize = 48;
const SECTION: usize = 12;

/// Patches of the O-ring in `groove` about the axis through (x, z), whose
/// groove opens at the height `top`; none without a ring of the norm.
pub fn patches(groove: &Groove, [x, z]: [f64; 2], top: f64) -> Vec<Patch> {
    let Some(size) = groove.ring.as_ref().and_then(|ring| ring.ring()) else {
        return Vec::new();
    };
    let cord = size.d2 / 2.0;
    let high = (groove.depth / 2.0).min(cord);
    let wide = (cord * cord / high).min(groove.width / 2.0);
    let center = groove.diameter / 2.0;
    let level = top - groove.depth + high;
    let point = |around: usize, section: usize| {
        let turn = TAU * around as f64 / AROUND as f64;
        let angle = TAU * section as f64 / SECTION as f64;
        let radius = center + wide * angle.cos();
        [
            x + radius * turn.cos(),
            level + high * angle.sin(),
            z + radius * turn.sin(),
        ]
    };
    let mut patches = Vec::with_capacity(AROUND * SECTION);
    for around in 0..AROUND {
        let turn = TAU * (around as f64 + 0.5) / AROUND as f64;
        for section in 0..SECTION {
            let angle = TAU * (section as f64 + 0.5) / SECTION as f64;
            let [outward, upward] = [angle.cos() / wide, angle.sin() / high];
            let length = outward.hypot(upward);
            let [outward, upward] = [outward / length, upward / length];
            patches.push(Patch {
                points: vec![
                    point(around, section),
                    point(around + 1, section),
                    point(around + 1, section + 1),
                    point(around, section + 1),
                ],
                normal: [outward * turn.cos(), upward, outward * turn.sin()],
                fill: Some(RING_TINT),
                outlined: false,
            });
        }
    }
    patches
}
