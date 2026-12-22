// BoltJointCheck - crates/bjc-core/src/series/follow.rs
// What follows a changed value of the joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! - Bolt length: the bolt grows with the clamp length and takes the next
//!   standard length, so it reaches as far beyond the parts as before or a
//!   little further. In a tapped body it ends above the ground of the body.
//!   Bolts that are no standard bolts keep their length.
//! - Load points: a point on the outer face of the changed body or beyond
//!   it moves with that face. A point between interface and face stays.
//! - Layout: a line or a grid keeps its middle; its reference point is the
//!   first bolt.

use super::{Kind, Quantity};
use crate::calc::single::resilience::clamp_length;
use crate::fastener::Fastener;
use crate::model::Joint;
use crate::sizing::{length_from, length_up_to, standard_bolt};

const TOLERANCE: f64 = 1e-6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Follow {
    pub bolt_length: bool,
    pub load_points: bool,
    /// Lines and grids of bolts keep their middle.
    pub middle: bool,
}

impl Follow {
    pub const ALL: Follow = Follow {
        bolt_length: true,
        load_points: true,
        middle: true,
    };
    pub const NONE: Follow = Follow {
        bolt_length: false,
        load_points: false,
        middle: false,
    };
}

/// Whether a bolt in use can take another length.
pub fn adjustable_bolts(joint: &Joint) -> bool {
    let used = joint.used_fasteners().into_iter();
    let mut kinds = used.filter_map(|index| joint.fasteners.get(index));
    kinds.any(standard_bolt)
}

/// The bolt `before` in the changed joint.
fn fitted_bolt(old: &Joint, new: &Joint, before: &Fastener) -> Fastener {
    let mut after = before.clone();
    let clamped = clamp_length(new, before);
    let grown = clamped - clamp_length(old, before);
    let mut length = before.bolt_length;
    if grown.abs() > TOLERANCE {
        length = length_from(before.bolt_length + grown);
    }
    if !new.assembly.has_nut() {
        let head = before.bolt_length - before.length_below_bearing();
        let base = clamped + head;
        let deepest = base + new.bodies.first().map_or(0.0, |body| body.thickness);
        if length > deepest + TOLERANCE {
            let listed = length_up_to(deepest).filter(|length| *length > base);
            length = listed.unwrap_or(deepest);
        }
    }
    after.bolt_length = length;
    if before.shank_length > 0.0 {
        let shank = before.shank_length + length - before.bolt_length;
        after.shank_length = shank.clamp(0.0, clamped.max(0.0));
    }
    after
}

/// Height of the outer face of the body above the interface plane; the
/// first body lies below it.
fn outer_face(joint: &Joint, body: usize) -> f64 {
    if body == 0 {
        return -joint.bodies[0].thickness;
    }
    let above = &joint.bodies[1..=body];
    above.iter().map(|body| body.thickness).sum()
}

fn move_loads(body: usize, old: &Joint, new: &mut Joint) {
    let face = outer_face(old, body);
    let way = outer_face(new, body) - face;
    for load in &mut new.loads {
        let height = &mut load.point[1];
        let outside = match body {
            0 => *height <= face + TOLERANCE,
            _ => *height >= face - TOLERANCE,
        };
        if outside {
            *height += way;
        }
    }
}

/// The middle between the outermost bolts of the pattern.
fn middle(joint: &Joint, pattern: usize) -> [f64; 2] {
    let offsets = joint.patterns[pattern].layout.offsets();
    let last = offsets.last().copied().unwrap_or_default();
    last.map(|offset| offset / 2.0)
}

/// Adjusts `new`, which has the changed value, to it.
pub(super) fn adjust(quantity: Quantity, old: &Joint, new: &mut Joint, follow: Follow) {
    let index = quantity.index;
    if quantity.kind == Kind::Thickness {
        if follow.load_points {
            move_loads(index, old, new);
        }
        for kind in old.used_fasteners() {
            let before = &old.fasteners[kind];
            if follow.bolt_length && standard_bolt(before) {
                new.fasteners[kind] = fitted_bolt(old, new, before);
            }
        }
    }
    if follow.middle && quantity.kind.grows_layout(old, index) {
        let [before, after] = [middle(old, index), middle(new, index)];
        let pattern = &mut new.patterns[index];
        pattern.x += before[0] - after[0];
        pattern.z += before[1] - after[1];
    }
}
