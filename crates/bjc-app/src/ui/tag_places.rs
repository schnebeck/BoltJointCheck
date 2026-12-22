// BoltJointCheck - crates/bjc-app/src/ui/tag_places.rs
// Free places for the tags of the bolts in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A tag stands to the lower right of its mark. Where another tag covers
//! that place, it moves to another side of the mark and then further out,
//! until it covers nothing or the tries are used up; then the place with
//! the smallest overlap counts.

use eframe::egui::{Pos2, Rect, Vec2};

/// Gap in points between a mark and its tag beside it and below it.
const GAP: Vec2 = Vec2::new(7.0, 3.0);
/// Growth of the distance from one ring of places to the next.
const STEP: f32 = 16.0;
const RINGS: usize = 6;
/// Sides of the mark: right or left, below or above.
const SIDES: [[f32; 2]; 4] = [[1.0, 1.0], [-1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
/// A tag further than this from its mark needs a line to it.
const NEAR: f32 = 12.0;

/// Area of a tag of the `size` on one side of the mark at `at`.
fn area(at: Pos2, size: Vec2, [across, down]: [f32; 2], shift: Vec2) -> Rect {
    let gap = GAP + shift;
    let left = if across > 0.0 {
        at.x + gap.x
    } else {
        at.x - gap.x - size.x
    };
    let top = if down > 0.0 {
        at.y + gap.y
    } else {
        at.y - gap.y - size.y
    };
    Rect::from_min_size(Pos2::new(left, top), size)
}

fn shared(one: Rect, other: Rect) -> f32 {
    let common = one.intersect(other);
    if common.is_positive() {
        common.area()
    } else {
        0.0
    }
}

/// Area for the tag of the mark at `at`, clear of the areas `taken` and
/// inside `surface` where such a place exists.
pub fn free(at: Pos2, size: Vec2, taken: &[Rect], surface: Rect) -> Rect {
    let mut best = area(at, size, SIDES[0], Vec2::ZERO);
    let mut least = f32::INFINITY;
    for ring in 0..RINGS {
        let far = STEP * ring as f32;
        for shift in [Vec2::new(0.0, far), Vec2::new(far, 0.0)] {
            for side in SIDES {
                let found = area(at, size, side, shift);
                let outside = size.x * size.y - shared(found, surface);
                let covered = taken.iter().map(|other| shared(found, *other)).sum::<f32>();
                let bad = outside + covered;
                if bad < least {
                    best = found;
                    least = bad;
                }
                if bad <= f32::EPSILON {
                    return found;
                }
            }
        }
    }
    best
}

/// The end of the line from the mark at `at` to its tag; none for a tag
/// beside its mark.
pub fn leader(at: Pos2, tag: Rect) -> Option<Pos2> {
    let end = tag.clamp(at);
    ((end - at).length() > NEAR).then_some(end)
}
