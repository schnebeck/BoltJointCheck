// BoltJointCheck - crates/bjc-fem/src/weld_side.rs
// The side of a loop a point has to keep to while joining.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A loop that keeps others inside or outside of it tells for every point
//! of a later loop whether it lies on the wanted side: beside an edge by
//! the side of that edge, at a corner by the sides of both edges there.
//! A point on the wrong side moves to the wanted side by the distance to
//! keep.

use crate::outline::Point;
use crate::weld_near::{foot, Segment, Segments};

/// Turn of the point against the directed edge: positive on its left.
pub fn side(point: Point, from: Point, to: Point) -> f64 {
    let along = [to[0] - from[0], to[1] - from[1]];
    along[0] * (point[1] - from[1]) - along[1] * (point[0] - from[0])
}

/// Beside a corner of a loop that keeps others on one side, the point lies
/// on the wrong side when it is on the wrong side of both edges at the
/// corner, or of one of them where the corner points into the wanted side.
/// The other edge of the corner is searched among the nearby edges; the
/// place on the wanted side lies along the mean normal of the two edges.
fn corner_side(near: &Segments, segment: usize, point: Point, left: bool) -> Option<Point> {
    let edge = near.list[segment];
    let share = foot(point, edge.from, edge.to).0;
    let [before, after] = if share <= 0.0 {
        let other = near.list.iter().find(|other| {
            other.owner == edge.owner && other.to == edge.from && other.from != edge.to
        })?;
        [*other, edge]
    } else {
        let other = near.list.iter().find(|other| {
            other.owner == edge.owner && other.from == edge.to && other.to != edge.from
        })?;
        [edge, *other]
    };
    let wanted = |one: &Segment| {
        let turn = side(point, one.from, one.to);
        turn != 0.0 && (turn > 0.0) == left
    };
    let corner = before.to;
    let bend = side(after.to, before.from, before.to);
    let pointed = bend != 0.0 && (bend > 0.0) == left;
    let right = if pointed {
        wanted(&before) && wanted(&after)
    } else {
        wanted(&before) || wanted(&after)
    };
    if right {
        return None;
    }
    let normal = |one: &Segment| {
        let along = [one.to[0] - one.from[0], one.to[1] - one.from[1]];
        let length = along[0].hypot(along[1]).max(f64::MIN_POSITIVE);
        let sign = if left { 1.0 } else { -1.0 };
        [-along[1] * sign / length, along[0] * sign / length]
    };
    let [one, two] = [normal(&before), normal(&after)];
    let mean = [one[0] + two[0], one[1] + two[1]];
    let length = mean[0].hypot(mean[1]);
    let apart = edge.keep?.apart;
    (length > 0.0).then(|| {
        [
            corner[0] + mean[0] / length * apart,
            corner[1] + mean[1] / length * apart,
        ]
    })
}

/// The place on the wanted side for a point on the wrong side of a loop
/// that keeps others on one side. Every such loop is tested at its own
/// nearest edge, since a loop without a side may run on the same place and
/// hide it from the nearest edge of all.
pub fn sided(point: Point, near: &Segments, pool: &[usize]) -> Option<Point> {
    let mut owners: Vec<usize> = Vec::new();
    for at in pool {
        let edge = near.list[*at];
        let known = edge.keep.is_some_and(|keep| keep.left.is_some());
        if known && !owners.contains(&edge.owner) {
            owners.push(edge.owner);
        }
    }
    for owner in owners {
        let mine: Vec<usize> = pool
            .iter()
            .copied()
            .filter(|at| near.list[*at].owner == owner)
            .collect();
        let Some((segment, at, _)) = near.nearest(point, &mine, true) else {
            continue;
        };
        let edge = near.list[segment];
        let Some((keep, left)) = edge.keep.and_then(|keep| Some((keep, keep.left?))) else {
            continue;
        };
        let share = foot(point, edge.from, edge.to).0;
        if share <= 0.0 || share >= 1.0 {
            if let Some(moved) = corner_side(near, segment, point, left) {
                return Some(moved);
            }
            continue;
        }
        let cross = side(point, edge.from, edge.to);
        if cross == 0.0 || (cross > 0.0) == left {
            continue;
        }
        let along = [edge.to[0] - edge.from[0], edge.to[1] - edge.from[1]];
        let length = along[0].hypot(along[1]);
        let turn = if left { keep.apart } else { -keep.apart } / length;
        return Some([at[0] - along[1] * turn, at[1] + along[0] * turn]);
    }
    None
}
