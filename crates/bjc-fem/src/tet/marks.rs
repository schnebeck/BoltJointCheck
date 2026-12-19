// BoltJointCheck - crates/bjc-fem/src/tet/marks.rs
// Marks of the chains that tell which chains of a part bound one wall.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A chain runs on a circle of the joint when its points keep one distance
//! from the centre, else it is known by its smallest corner. Of the circles
//! around that centre the chain takes the one whose radius its division
//! gives, not the one nearest to the distance of its corners: a coarse
//! division lies further out than the circle and could otherwise come
//! nearer to a slightly larger circle around the same centre. Loops of two
//! circles with one centre and nearly one radius are joined into one
//! polygon, so a wall may start on the one circle and end on the other.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::outline::{distance, Point, Ring};
use crate::tet::chains::key;
use crate::tet::parts::Context;

/// Spread of the distances of chain points that still counts as one circle.
const ROUND: f64 = 1e-9;
/// Largest relative gap between the circle and the radius of the points.
const NEAR: f64 = 0.2;
/// Difference from the full turn, in radians, below which the steps
/// between the corners of a chain go round the centre once.
const TURN: f64 = 1e-6;

/// Corners of a chain on a circle polygon: the largest distance from the
/// centre and the angular steps between the corners in chain order, the
/// last back to the first, each in [0, pi].
fn corners(points: &[Point], center: Point) -> Option<(f64, Vec<f64>)> {
    let distances: Vec<f64> = points
        .iter()
        .map(|point| distance(*point, center))
        .collect();
    let outer = distances.iter().copied().fold(0.0, f64::max);
    let corner = |at: &usize| outer - distances[*at] <= ROUND * outer;
    let corners: Vec<usize> = (0..points.len()).filter(corner).collect();
    if corners.len() < 2 {
        return None;
    }
    let turn = |at: usize| {
        let point = points[at];
        (point[1] - center[1]).atan2(point[0] - center[0])
    };
    let step = |pair: usize| {
        let [one, two] = [corners[pair], corners[(pair + 1) % corners.len()]];
        let step = (turn(two) - turn(one)).rem_euclid(TAU);
        step.min(TAU - step)
    };
    let steps: Vec<f64> = (0..corners.len()).map(step).collect();
    // The step back to the first corner bounds no side of an open arc.
    let sides = &steps[..steps.len() - 1];
    let widest = sides.iter().copied().fold(0.0, f64::max);
    if widest >= FRAC_PI_2 {
        return None;
    }
    let sagitta = outer * (1.0 - (widest / 2.0).cos()) + ROUND * outer;
    let round = distances.iter().all(|reach| outer - reach <= sagitta);
    round.then_some((outer, steps))
}

/// Distance of the polygon corners from the centre, if the points lie on
/// one circle polygon: the corners keep one distance, and the points the
/// refinement of the planes put on its sides lie inside by at most the
/// sagitta of the widest step between corners.
pub fn reach(points: &[Point], center: Point) -> Option<f64> {
    corners(points, center).map(|(outer, _)| outer)
}

/// Whether the points run along the circle of the ring: inside its frame
/// polygon, or on a division of the free mesher around its centre that
/// gives its radius. The free mesher divides a circle by the size field
/// into another number of corners than the frame, whose corners then lie
/// further out than those of the frame polygon.
pub fn along(points: &[Point], ring: &Ring) -> bool {
    let framed = points
        .iter()
        .all(|point| distance(*point, ring.center) <= ring.reach * (1.0 + 1e-6));
    let divided = radius_of(points, ring.center)
        .is_some_and(|radius| (radius - ring.radius).abs() <= NEAR * ring.radius);
    framed || divided
}

/// Radius of the circle whose division gave the corners. A division puts
/// its corners at the distance that gives their polygon the area of the
/// circle (see `loops`), so the radius is that distance over the root of
/// the full turn by the sum of the sines of the steps. A chain that does
/// not go round the centre once gives its distance.
fn radius_of(points: &[Point], center: Point) -> Option<f64> {
    let (outer, steps) = corners(points, center)?;
    let turned: f64 = steps.iter().sum();
    if (turned - TAU).abs() > TURN {
        return Some(outer);
    }
    let sines: f64 = steps.iter().map(|step| step.sin()).sum();
    Some(outer / (TAU / sines).sqrt())
}

/// The circle of the joint the points lie on, if any: of all circles
/// around their common centre the one nearest to the radius whose
/// division gives the points.
pub fn circle_of(context: &Context, points: &[Point]) -> Option<usize> {
    let gap = |(center, radius): &(Point, f64)| {
        radius_of(points, *center).map(|found| (found - radius).abs() / radius)
    };
    let gaps = context.circles.iter().map(gap).enumerate();
    let near =
        gaps.filter_map(|(index, gap)| gap.filter(|gap| *gap <= NEAR).map(|gap| (index, gap)));
    near.min_by(|one, two| one.1.total_cmp(&two.1))
        .map(|(index, _)| index)
}

/// Mark of the curve a chain runs on: its circle or its smallest corner.
pub fn mark(context: &Context, level: usize, chain: &[usize]) -> Option<[u64; 2]> {
    let plane = &context.levels[level];
    let points: Vec<Point> = chain.iter().map(|vertex| plane.points[*vertex]).collect();
    match circle_of(context, &points) {
        Some(circle) => Some([u64::MAX, circle as u64]),
        None => key(&plane.points, chain),
    }
}

/// Largest relative distance of two centres that still counts as one.
const CENTRE: f64 = 1e-9;

/// The free chain on another sheet that bounds one wall with a chain of
/// `sheet` with the mark: one with the same mark, else one on the circle
/// around the same centre with the nearest radius.
pub fn partner(
    context: &Context,
    free: &[(usize, usize, [u64; 2])],
    sheet: usize,
    mark: [u64; 2],
) -> Option<usize> {
    let other = |entry: &&(usize, usize, [u64; 2])| entry.0 != sheet;
    if let Some(found) = free
        .iter()
        .position(|entry| entry.2 == mark && entry.0 != sheet)
    {
        return Some(found);
    }
    if mark[0] != u64::MAX {
        return None;
    }
    let (center, radius) = context.circles[mark[1] as usize];
    let gap = |entry: &(usize, usize, [u64; 2])| -> Option<f64> {
        if entry.2[0] != u64::MAX {
            return None;
        }
        let (there, reach) = context.circles[entry.2[1] as usize];
        let near = distance(center, there) <= CENTRE * radius.max(reach);
        let gap = (reach - radius).abs() / radius;
        (near && gap <= NEAR).then_some(gap)
    };
    free.iter()
        .filter(other)
        .filter_map(|entry| gap(entry).map(|gap| (entry, gap)))
        .min_by(|one, two| one.1.total_cmp(&two.1))
        .and_then(|(best, _)| free.iter().position(|entry| std::ptr::eq(entry, best)))
}
