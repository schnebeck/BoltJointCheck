// BoltJointCheck - crates/bjc-fem/src/weld_near.rs
// Edges of the loops near a loop that is joined to them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::outline::{area, distance, Point};
use crate::weld::{Class, Loop};

/// One edge of a loop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    /// Number of the loop in the list.
    pub owner: usize,
    /// Number of the corner the edge starts at.
    pub index: usize,
    pub from: Point,
    pub to: Point,
    /// Set where the loop keeps away from this edge instead of following it.
    pub keep: Option<Keep>,
}

/// How a loop keeps away from an edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keep {
    /// Distance to keep.
    pub apart: f64,
    /// Whether the loop has to lie left of the edge; `None` leaves it on
    /// the side it is on.
    pub left: Option<bool>,
}

/// Nearest place on the edge: its share along the edge between zero and
/// one, the place and the distance of the point from it.
pub fn foot(point: Point, from: Point, to: Point) -> (f64, Point, f64) {
    let along = [to[0] - from[0], to[1] - from[1]];
    let square = along[0] * along[0] + along[1] * along[1];
    let share = if square > 0.0 {
        ((point[0] - from[0]) * along[0] + (point[1] - from[1]) * along[1]) / square
    } else {
        0.0
    };
    let share = share.clamp(0.0, 1.0);
    let at = match share {
        share if share <= 0.0 => from,
        share if share >= 1.0 => to,
        share => [from[0] + along[0] * share, from[1] + along[1] * share],
    };
    (share, at, distance(point, at))
}

/// Smallest and largest coordinates of the points, grown by the margin.
fn bounds(points: &[Point], margin: f64) -> [Point; 2] {
    let mut low = [f64::MAX, f64::MAX];
    let mut high = [f64::MIN, f64::MIN];
    for point in points {
        for axis in 0..2 {
            low[axis] = low[axis].min(point[axis] - margin);
            high[axis] = high[axis].max(point[axis] + margin);
        }
    }
    [low, high]
}

fn meet(first: &[Point; 2], second: &[Point; 2]) -> bool {
    (0..2).all(|axis| first[0][axis] <= second[1][axis] && second[0][axis] <= first[1][axis])
}

/// Edges of the loops a loop follows or keeps away from, as far as they
/// lie near it.
#[derive(Debug, Clone, Default)]
pub struct Segments {
    pub list: Vec<Segment>,
}

impl Segments {
    /// Edges of the loops in `before` that a loop of this class, family and
    /// reach follows or keeps away from and that lie within the margin of
    /// the box around `points`.
    pub fn of(
        before: &[Loop],
        kin: (Class, Option<usize>, f64),
        points: &[Point],
        margin: f64,
    ) -> Segments {
        let frame = bounds(points, margin);
        let mut list = Vec::new();
        for (owner, other) in before.iter().enumerate() {
            let related = kin.1.is_some() && kin.1 == other.family;
            let apart = if other.reach > 0.0 {
                kin.2.min(other.reach)
            } else {
                kin.2
            };
            // The inside of a loop that runs counterclockwise is on its left.
            let left = other
                .solid
                .map(|inside| inside == (area(&other.points) > 0.0));
            let keep = kin.0.avoids(other.class).then_some(Keep { apart, left });
            let near = (keep.is_some() || kin.0.follows(other.class)) && !related;
            if !near || !meet(&frame, &bounds(&other.points, 0.0)) {
                continue;
            }
            for (index, from) in other.points.iter().enumerate() {
                let to = other.points[(index + 1) % other.points.len()];
                if meet(&frame, &bounds(&[*from, to], 0.0)) {
                    list.push(Segment {
                        owner,
                        index,
                        from: *from,
                        to,
                        keep,
                    });
                }
            }
        }
        Segments { list }
    }

    /// The edges the loop follows, without those it keeps away from.
    pub fn followed(mut self) -> Segments {
        self.list.retain(|edge| edge.keep.is_none());
        self
    }

    /// Numbers of the edges within the margin of the box around an edge.
    pub fn around(&self, from: Point, to: Point, margin: f64) -> Vec<usize> {
        let frame = bounds(&[from, to], margin);
        let close = |index: &usize| {
            let edge = &self.list[*index];
            meet(&frame, &bounds(&[edge.from, edge.to], 0.0))
        };
        (0..self.list.len()).filter(close).collect()
    }

    /// The edge of the pool nearest to the point, among the edges the loop
    /// keeps away from or among those it follows: its number, the nearest
    /// place on it and the distance. The first of equally near edges wins.
    pub fn nearest(&self, point: Point, pool: &[usize], kept: bool) -> Option<(usize, Point, f64)> {
        let mut best: Option<(usize, Point, f64)> = None;
        for index in pool {
            let edge = &self.list[*index];
            if edge.keep.is_some() != kept {
                continue;
            }
            let (_, at, apart) = foot(point, edge.from, edge.to);
            if best.is_none_or(|found| apart < found.2) {
                best = Some((*index, at, apart));
            }
        }
        best
    }

    /// Numbers of the edges with the same two ends as the edge, itself
    /// included: loops that share an edge.
    pub fn twins(&self, segment: usize) -> Vec<usize> {
        let edge = self.list[segment];
        let same = |index: &usize| {
            let other = &self.list[*index];
            (other.from == edge.from && other.to == edge.to)
                || (other.from == edge.to && other.to == edge.from)
        };
        (0..self.list.len()).filter(same).collect()
    }

    /// Ends of the edges within the margin of the box around an edge, each
    /// once, in the order of the list.
    pub fn corners_around(&self, from: Point, to: Point, margin: f64) -> Vec<Point> {
        let frame = bounds(&[from, to], margin);
        let mut corners: Vec<Point> = Vec::new();
        for end in self.list.iter().flat_map(|edge| [edge.from, edge.to]) {
            if meet(&frame, &bounds(&[end], 0.0)) && !corners.contains(&end) {
                corners.push(end);
            }
        }
        corners
    }
}
