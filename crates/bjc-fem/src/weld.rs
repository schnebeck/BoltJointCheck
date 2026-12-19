// BoltJointCheck - crates/bjc-fem/src/weld.rs
// Joins constraint loops of the plan where they run closer than a tolerance.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Loops that touch, cross at a flat angle or run side by side at a small
//! distance leave wedges and strips that no triangulation fills with
//! well-shaped triangles. The loops are therefore joined before the
//! triangulation: a loop follows the loops before it wherever it comes
//! closer than its reach, and leaves them at an angle of about 30 degrees
//! or more. Afterwards two loops share corners and whole edges, or keep
//! about half the reach of distance. Openings share nothing: a point in
//! common of a hole or counterbore with another opening or with an outline
//! would pinch the material between them. There the later loop keeps a
//! distance instead, so a thin wall stays a wall the mesh can fill.

use std::collections::BTreeMap;

use crate::finding::Finding;
use crate::outline::{distance, Point};
use crate::weld_near::{foot, Segments};
use crate::weld_path::threaded;
use crate::weld_spot::{held, Hold, Spot};

/// What a loop bounds; decides which loops before it it follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Wall of a bolt hole: follows nothing and keeps away from the holes
    /// before it; only bearing rings follow it.
    Hole,
    /// Outline or bore of a body: follows the outlines before it and keeps
    /// away from holes.
    Outline,
    /// Counterbore: follows nothing and keeps away from outlines, holes
    /// and counterbores.
    Sink,
    /// Edge of a bearing ring: follows every loop.
    Ring,
}

impl Class {
    pub fn follows(self, other: Class) -> bool {
        match self {
            Class::Hole | Class::Sink => false,
            Class::Outline => other == Class::Outline,
            Class::Ring => true,
        }
    }

    /// Whether a loop of this class keeps a distance from a loop of the
    /// other one.
    pub fn avoids(self, other: Class) -> bool {
        match self {
            Class::Hole | Class::Outline => other == Class::Hole,
            Class::Sink => other != Class::Ring,
            Class::Ring => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Loop {
    pub points: Vec<Point>,
    pub class: Class,
    /// Loops of one family never follow each other: the circles of a bolt
    /// share one number, the two loops of a hollow structure another; an
    /// outline or a bore of a body has none.
    pub family: Option<usize>,
    /// Distance below which the loop follows a loop before it. From a loop
    /// it keeps away from, it keeps the smaller reach of the two.
    pub reach: f64,
    /// Where a loop that keeps away from this one has to lie: inside it
    /// (`Some(true)`), outside it (`Some(false)`) or on the side it is on.
    pub solid: Option<bool>,
    /// Largest distance by which joining moved a point of the loop.
    pub moved: f64,
}

/// Largest number of trial points along one edge.
const TRIALS: usize = 4000;
/// Share of the reach by which a point has to leave its edge to bend it.
const BEND: f64 = 0.01;

/// The corners of the loop and trial points along its edges near the loops
/// before it, each with the place it is held at.
fn spots(points: &[Point], near: &Segments, reach: f64) -> Vec<Spot> {
    let mut list: Vec<Spot> = Vec::new();
    let all: Vec<usize> = (0..near.list.len()).collect();
    for (index, from) in points.iter().enumerate() {
        let to = points[(index + 1) % points.len()];
        let mut corner = held(*from, near, &all, reach, &list);
        corner.own = true;
        corner.off = distance(*from, corner.at);
        corner.bent = corner.off > BEND * reach;
        list.push(corner);
        let pool = near.around(*from, to, 2.0 * reach);
        if pool.is_empty() {
            continue;
        }
        let wanted = (2.0 * distance(*from, to) / reach).ceil();
        let pieces = wanted.min(TRIALS as f64) as usize;
        for step in 1..pieces {
            let share = step as f64 / pieces as f64;
            let trial = [
                from[0] + (to[0] - from[0]) * share,
                from[1] + (to[1] - from[1]) * share,
            ];
            let close = |found: (usize, Point, f64)| found.2 < 2.0 * reach;
            let kinds = [true, false];
            let beside = |kept: &bool| near.nearest(trial, &pool, *kept).is_some_and(close);
            if !kinds.iter().any(beside) {
                continue;
            }
            let mut spot = held(trial, near, &pool, reach, &list);
            spot.off = foot(spot.at, *from, to).2;
            spot.bent = spot.off > BEND * reach;
            list.push(spot);
        }
    }
    list
}

/// Whether the spot lies on the edge `segment` of a loop before.
fn on_edge(spot: &Spot, segment: usize, near: &Segments) -> bool {
    let edge = near.list[segment];
    match spot.hold {
        Hold::Edge(other) => other == segment,
        Hold::Corner => spot.at == edge.from || spot.at == edge.to,
        Hold::Free | Hold::Away => false,
    }
}

/// Drops the points the loop does not need: free trial points away from a
/// bend, and held points between two points on the same edge.
fn thinned(mut list: Vec<Spot>, near: &Segments) -> Vec<Spot> {
    list.dedup_by(|second, first| {
        let twice = second.at == first.at;
        if twice {
            first.own |= second.own;
            first.bent |= second.bent;
            first.off = first.off.min(second.off);
        }
        twice
    });
    let count = list.len();
    let keep = |index: &usize| {
        let spot = &list[*index];
        let before = &list[(*index + count - 1) % count];
        let after = &list[(*index + 1) % count];
        match spot.hold {
            Hold::Free => spot.own || before.bent || after.bent,
            Hold::Corner | Hold::Away => true,
            Hold::Edge(segment) => {
                !(on_edge(before, segment, near) && on_edge(after, segment, near))
            }
        }
    };
    (0..count).filter(keep).map(|index| list[index]).collect()
}

/// Joins the loop `index` to the loops before it and gives those the
/// points the loop holds on to along their edges.
fn join(loops: &mut [Loop], index: usize) -> Result<(), Finding> {
    let (before, rest) = loops.split_at_mut(index);
    let own = &mut rest[0];
    let reach = own.reach;
    let class = own.class;
    let kin = (class, own.family, reach);
    let near = Segments::of(before, kin, &own.points, 2.0 * reach);
    if near.list.is_empty() {
        return Ok(());
    }
    let kept = thinned(spots(&own.points, &near, reach), &near);
    // A point made on an edge goes into every loop that owns this edge.
    let mut made: BTreeMap<(usize, usize), Vec<(f64, Point)>> = BTreeMap::new();
    for spot in &kept {
        let Hold::Edge(segment) = spot.hold else {
            continue;
        };
        for twin in near.twins(segment) {
            let edge = near.list[twin];
            let along = foot(spot.at, edge.from, edge.to).0;
            let entry = made.entry((edge.owner, edge.index)).or_default();
            if !entry.iter().any(|(_, point)| *point == spot.at) {
                entry.push((along, spot.at));
            }
        }
    }
    // From the last edge of a loop to its first, so the numbers stay valid.
    for ((owner, edge), mut points) in made.into_iter().rev() {
        points.sort_by(|first, second| first.0.total_cmp(&second.0));
        let places = points.into_iter().map(|(_, point)| point);
        before[owner].points.splice(edge + 1..edge + 1, places);
    }
    let mut moved = kept.iter().map(|spot| spot.off).fold(0.0, f64::max);
    let path: Vec<Point> = kept.iter().map(|spot| spot.at).collect();
    let renewed = Segments::of(before, kin, &path, reach).followed();
    let points = threaded(path, &renewed, reach / 2.0, &mut moved);
    if points.len() < 3 {
        return Err(Finding::Triangulation);
    }
    own.points = points;
    own.moved = moved;
    Ok(())
}

/// Joins every loop to the loops before it, in the order of the list.
pub fn weld(loops: &mut [Loop]) -> Result<(), Finding> {
    for index in 1..loops.len() {
        join(loops, index)?;
    }
    Ok(())
}
