// BoltJointCheck - crates/bjc-fem/src/weld_spot.rs
// The place a point of a loop takes next to the loops before it.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::outline::{distance, Point};
use crate::weld_near::{foot, Segments};
use crate::weld_side::{side, sided};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hold {
    /// Further than the reach from every loop before.
    Free,
    /// On a corner of a loop before.
    Corner,
    /// On the edge with this number among the edges nearby.
    Edge(usize),
    /// Moved off a loop the point keeps away from.
    Away,
}

#[derive(Debug, Clone, Copy)]
pub struct Spot {
    pub at: Point,
    /// Distance of the place from the edge or corner the point lay on.
    pub off: f64,
    pub hold: Hold,
    /// Corner of the loop itself, not a trial point along an edge.
    pub own: bool,
    /// Whether joining moved the point off the edge it lay on.
    pub bent: bool,
}

/// Moves the point off the nearest edge it keeps away from, if it lies
/// closer than the distance to keep or on the wrong side of the edge.
fn kept_away(point: Point, near: &Segments, pool: &[usize]) -> Option<Point> {
    let (segment, at, gap) = near.nearest(point, pool, true)?;
    let edge = near.list[segment];
    let keep = edge.keep?;
    let along = [edge.to[0] - edge.from[0], edge.to[1] - edge.from[1]];
    let cross = side(point, edge.from, edge.to);
    // Beside a corner the edge alone does not tell the side.
    let share = foot(point, edge.from, edge.to).0;
    let beside = share > 0.0 && share < 1.0;
    let wrong = beside
        && keep
            .left
            .is_some_and(|left| cross != 0.0 && (cross > 0.0) != left);
    if let Some(moved) = sided(point, near, pool) {
        return Some(moved);
    }
    if !wrong && gap >= keep.apart {
        return None;
    }
    if !wrong && gap > 0.0 {
        let stretch = keep.apart / gap;
        return Some([
            at[0] + (point[0] - at[0]) * stretch,
            at[1] + (point[1] - at[1]) * stretch,
        ]);
    }
    let length = along[0].hypot(along[1]);
    if length <= 0.0 {
        return None;
    }
    let left = keep.left.unwrap_or(cross >= 0.0);
    let turn = if left { keep.apart } else { -keep.apart } / length;
    Some([at[0] - along[1] * turn, at[1] + along[0] * turn])
}

/// Where the point goes: off a loop it keeps away from, then onto a corner
/// near its foot on the nearest edge it follows, onto a point already made
/// on that edge, or onto the foot itself.
pub fn held(point: Point, near: &Segments, pool: &[usize], reach: f64, made: &[Spot]) -> Spot {
    let mut spot = Spot {
        at: point,
        off: 0.0,
        hold: Hold::Free,
        own: false,
        bent: false,
    };
    if let Some(away) = kept_away(point, near, pool) {
        spot.at = away;
        spot.hold = Hold::Away;
    }
    let Some((segment, at, gap)) = near.nearest(spot.at, pool, false) else {
        return spot;
    };
    if gap >= reach {
        return spot;
    }
    let edge = near.list[segment];
    let merge = reach / 2.0;
    let corner = [edge.from, edge.to]
        .into_iter()
        .find(|end| distance(*end, at) < merge);
    let same = |other: &&Spot| other.hold == Hold::Edge(segment) && distance(other.at, at) < merge;
    let earlier = made.iter().rev().find(same);
    (spot.at, spot.hold) = match (corner, earlier) {
        (Some(end), _) => (end, Hold::Corner),
        (None, Some(other)) => (other.at, other.hold),
        (None, None) => (at, Hold::Edge(segment)),
    };
    spot
}
