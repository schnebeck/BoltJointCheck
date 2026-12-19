// BoltJointCheck - crates/bjc-fem/src/tet/imprint.rs
// Common corners of the polygon curves where they meet or nearly meet.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The frame joins loops that run close: one loop follows another and
//! leaves it at a corner, which then lies on an edge of the other loop, or
//! two corners land a hair apart. A circle joined this way takes its frame
//! polygon first. A level triangulation of such curves has
//! triangles with no area beside these places. So corners closer than the
//! tolerance become one point, the first one met, and a corner on an edge
//! of another polygon becomes a corner of that edge too. Afterwards curves
//! that meet share their points; no point lies within the tolerance of an
//! edge it does not bound.

use crate::outline::{distance, Point};
use crate::tet::curves::{Curve, Shapes};

/// Distance of the point from the segment and the share along it.
fn along(point: Point, from: Point, to: Point) -> (f64, f64) {
    let axis = [to[0] - from[0], to[1] - from[1]];
    let length = axis[0] * axis[0] + axis[1] * axis[1];
    if length <= 0.0 {
        return (distance(point, from), 0.0);
    }
    let offset = [point[0] - from[0], point[1] - from[1]];
    let share = ((offset[0] * axis[0] + offset[1] * axis[1]) / length).clamp(0.0, 1.0);
    let foot = [from[0] + share * axis[0], from[1] + share * axis[1]];
    (distance(point, foot), share)
}

/// All curves; the bearing rings of heads, nuts and counterbores last.
fn curves(shapes: &mut Shapes) -> Vec<&mut Curve> {
    let mut all: Vec<&mut Curve> = Vec::new();
    for body in &mut shapes.bodies {
        all.push(&mut body.outer);
        all.extend(body.bore.iter_mut());
        if let Some((outer, inner)) = &mut body.adjoining {
            all.push(outer);
            all.extend(inner.iter_mut());
        }
    }
    let mut rings: Vec<&mut Curve> = Vec::new();
    for bolt in &mut shapes.bolts {
        all.push(&mut bolt.hole);
        rings.extend([&mut bolt.head, &mut bolt.nut]);
        rings.extend(bolt.sink.iter_mut().map(|(sink, _)| sink));
        rings.extend(bolt.chamfer.iter_mut());
    }
    all.extend(rings);
    all
}

/// Number of the loops of bodies and structures, which come first.
fn outlines(shapes: &Shapes) -> usize {
    let body = |body: &crate::tet::curves::BodyCurves| {
        let adjoining = body
            .adjoining
            .as_ref()
            .map_or(0, |(_, inner)| 1 + usize::from(inner.is_some()));
        1 + usize::from(body.bore.is_some()) + adjoining
    };
    shapes.bodies.iter().map(body).sum::<usize>()
}

fn polygons(shapes: &mut Shapes) -> Vec<&mut Vec<Point>> {
    curves(shapes)
        .into_iter()
        .filter_map(|curve| match curve {
            Curve::Polygon(points) => Some(points),
            Curve::Circle { .. } => None,
        })
        .collect()
}

/// The points of the curve: those of a polygon or the frame polygon of a
/// circle.
fn outline(curve: &Curve) -> &[Point] {
    match curve {
        Curve::Polygon(points) => points,
        Curve::Circle { polygon, .. } => polygon,
    }
}

/// Whether a corner of `one` lies within the tolerance of a side of `two`.
fn touches(one: &[Point], two: &[Point], tolerance: f64) -> bool {
    let bounds = |points: &[Point]| {
        let low = [0, 1].map(|axis| points.iter().map(|p| p[axis]).fold(f64::MAX, f64::min));
        let high = [0, 1].map(|axis| points.iter().map(|p| p[axis]).fold(f64::MIN, f64::max));
        (low, high)
    };
    let ((low, high), (there_low, there_high)) = (bounds(one), bounds(two));
    let apart = (0..2).any(|axis| {
        low[axis] > there_high[axis] + tolerance || there_low[axis] > high[axis] + tolerance
    });
    if apart || two.is_empty() {
        return false;
    }
    one.iter().any(|corner| {
        (0..two.len()).any(|at| {
            let next = two[(at + 1) % two.len()];
            along(*corner, two[at], next).0 <= tolerance
        })
    })
}

/// A circle of an outline whose frame polygon meets another outline, where
/// the frame joined the two, takes that polygon, until no such circle is
/// left. Circles away from other loops stay circles. Holes neither change
/// nor make others change: the frame keeps every loop away from them, and
/// a corner of a hole polygon taken into an outline would pinch the
/// material between them to one point. Bearing rings neither change nor
/// make others change: they bound contact faces inside a face and close no
/// wedge.
fn follow(shapes: &mut Shapes, tolerance: f64) {
    let count = outlines(shapes);
    let mut all = curves(shapes);
    for _ in 0..all.len() {
        let loops: Vec<Vec<Point>> = all.iter().map(|curve| outline(curve).to_vec()).collect();
        let mut changed = false;
        for index in 0..count {
            if !matches!(&*all[index], Curve::Circle { .. }) || loops[index].is_empty() {
                continue;
            }
            let meets = (0..count)
                .filter(|other| *other != index && !all[*other].same(&*all[index]))
                .any(|other| touches(&loops[index], &loops[other], tolerance));
            if meets {
                *all[index] = Curve::Polygon(loops[index].clone());
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}

/// Joins corners closer than `tolerance` and puts corners that lie on
/// another polygon's edge into that edge.
pub fn imprint(shapes: &mut Shapes, tolerance: f64) {
    follow(shapes, tolerance);
    let mut loops = polygons(shapes);
    let mut kept: Vec<Point> = Vec::new();
    for points in loops.iter_mut() {
        for point in points.iter_mut() {
            match kept
                .iter()
                .find(|other| distance(**other, *point) <= tolerance)
            {
                Some(other) => *point = *other,
                None => kept.push(*point),
            }
        }
        points.dedup();
        while points.len() > 1 && points.first() == points.last() {
            points.pop();
        }
    }
    for points in loops.iter_mut() {
        let mut result = Vec::with_capacity(points.len());
        for at in 0..points.len() {
            let from = points[at];
            let to = points[(at + 1) % points.len()];
            result.push(from);
            let mut inside: Vec<(f64, Point)> = kept
                .iter()
                .filter(|corner| !points.contains(corner))
                .filter_map(|corner| {
                    let (gap, share) = along(*corner, from, to);
                    (gap <= tolerance && share > 0.0 && share < 1.0).then_some((share, *corner))
                })
                .collect();
            inside.sort_by(|a, b| a.0.total_cmp(&b.0));
            result.extend(inside.into_iter().map(|(_, corner)| corner));
        }
        result.dedup();
        **points = result;
    }
}
