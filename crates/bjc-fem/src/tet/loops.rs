// BoltJointCheck - crates/bjc-fem/src/tet/loops.rs
// Curves of a level, divided into points by the size field.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Points along a curve are spaced by the local length: the size field at
//! the height of the level, but at most twice the distance to the nearest
//! other curve, so a thin web between two curves gets triangles about as
//! wide as the web. Polygon edges that touch the divided edge and circles
//! equal to the divided circle do not count as neighbours. The length
//! depends on the place alone, so curves that share an edge or a circle
//! divide it alike.
//!
//! A polygon edge is divided from its lexicographically smaller end. A
//! circle is divided from angle zero, counterclockwise, and its points lie
//! on the radius that gives the polygon the area of the circle.

use std::f64::consts::TAU;

use crate::outline::{distance, Point};
use crate::tet::curves::Curve;
use crate::tet::field::Field;

/// Samples of the local length along one line, at most.
const SAMPLES: usize = 512;
/// Ends closer than this share of the field's smallest length are one point.
const TOUCH: f64 = 1e-9;
/// Fewest points on a circle.
const CIRCLE_LEAST: usize = 8;

fn segment_distance(point: Point, from: Point, to: Point) -> f64 {
    let along = [to[0] - from[0], to[1] - from[1]];
    let length = along[0] * along[0] + along[1] * along[1];
    let offset = [point[0] - from[0], point[1] - from[1]];
    let share = if length > 0.0 {
        ((offset[0] * along[0] + offset[1] * along[1]) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    distance(
        point,
        [from[0] + share * along[0], from[1] + share * along[1]],
    )
}

/// What the divided line is part of.
enum Own {
    Edge([Point; 2]),
    Circle(Point, f64),
}

struct Neighbours {
    edges: Vec<[Point; 2]>,
    circles: Vec<(Point, f64)>,
    touch: f64,
    floor: f64,
    height: f64,
}

impl Neighbours {
    fn local(&self, field: &Field, own: &Own, point: Point) -> f64 {
        let near = |one: Point, two: Point| distance(one, two) <= self.touch;
        let mut web = f64::MAX;
        for edge in &self.edges {
            let touches = match own {
                Own::Edge(ends) => ends
                    .iter()
                    .any(|end| near(*end, edge[0]) || near(*end, edge[1])),
                Own::Circle(..) => false,
            };
            if !touches {
                web = web.min(segment_distance(point, edge[0], edge[1]));
            }
        }
        for (center, radius) in &self.circles {
            let same = match own {
                Own::Circle(mine, size) => {
                    near(*mine, *center) && (size - radius).abs() <= self.touch
                }
                Own::Edge(_) => false,
            };
            if !same {
                web = web.min((distance(point, *center) - radius).abs());
            }
        }
        let size = field.size_at([point[0], self.height, point[1]]);
        size.min((2.0 * web).max(self.floor))
    }
}

/// Shares in (0, 1) that divide a line of the length so that the spacing
/// follows `size` (given at a share of the line); `step` is the sampling
/// distance of the size.
pub fn fractions(length: f64, step: f64, size: &dyn Fn(f64) -> f64) -> Vec<f64> {
    let count = ((length / step).ceil() as usize).clamp(4, SAMPLES);
    let density: Vec<f64> = (0..count)
        .map(|sample| 1.0 / size((sample as f64 + 0.5) / count as f64))
        .collect();
    let bin = length / count as f64;
    let total: f64 = density.iter().sum::<f64>() * bin;
    let parts = ((total - 0.05).ceil() as usize).clamp(1, SAMPLES);
    let mut shares = Vec::with_capacity(parts);
    let (mut sample, mut before) = (0, 0.0);
    for part in 1..parts {
        let target = total * part as f64 / parts as f64;
        while sample + 1 < count && before + density[sample] * bin < target {
            before += density[sample] * bin;
            sample += 1;
        }
        let within = ((target - before) / (density[sample] * bin)).clamp(0.0, 1.0);
        shares.push((sample as f64 + within) / count as f64);
    }
    shares
}

fn polygon(neighbours: &Neighbours, field: &Field, step: f64, points: &[Point]) -> Vec<Point> {
    let mut result = Vec::new();
    for (at, from) in points.iter().enumerate() {
        let to = points[(at + 1) % points.len()];
        result.push(*from);
        let swapped = (to[0], to[1]) < (from[0], from[1]);
        let (start, end) = if swapped { (to, *from) } else { (*from, to) };
        let place = |share: f64| {
            [
                start[0] + share * (end[0] - start[0]),
                start[1] + share * (end[1] - start[1]),
            ]
        };
        let own = Own::Edge([start, end]);
        let local = |share: f64| neighbours.local(field, &own, place(share));
        let mut inner: Vec<Point> = fractions(distance(start, end), step, &local)
            .into_iter()
            .map(place)
            .collect();
        if swapped {
            inner.reverse();
        }
        result.extend(inner);
    }
    result
}

fn circle(
    neighbours: &Neighbours,
    field: &Field,
    step: f64,
    center: Point,
    radius: f64,
) -> Vec<Point> {
    let place = |share: f64| {
        [
            center[0] + radius * (TAU * share).cos(),
            center[1] + radius * (TAU * share).sin(),
        ]
    };
    let own = Own::Circle(center, radius);
    let most = TAU * radius / CIRCLE_LEAST as f64;
    let local = |share: f64| neighbours.local(field, &own, place(share)).min(most);
    let mut shares = vec![0.0];
    shares.extend(fractions(TAU * radius, step, &local));
    if shares.len() < 3 {
        shares = vec![0.0, 1.0 / 3.0, 2.0 / 3.0];
    }
    let next = |at: usize| shares.get(at + 1).copied().unwrap_or(1.0);
    let sines: f64 = (0..shares.len())
        .map(|at| (TAU * (next(at) - shares[at])).sin())
        .sum();
    let reach = radius * (TAU / sines).sqrt();
    let corner = |share: &f64| {
        [
            center[0] + reach * (TAU * share).cos(),
            center[1] + reach * (TAU * share).sin(),
        ]
    };
    shares.iter().map(corner).collect()
}

/// The curves at the height as closed point loops; `all` are the curves
/// that count as neighbours and `floor` is the smallest spacing a thin web
/// may ask for.
pub fn divided(
    curves: &[&Curve],
    all: &[&Curve],
    field: &Field,
    height: f64,
    floor: f64,
) -> Vec<Vec<Point>> {
    let mut neighbours = Neighbours {
        edges: Vec::new(),
        circles: Vec::new(),
        touch: TOUCH * field.smallest(),
        floor,
        height,
    };
    for curve in all {
        match curve {
            Curve::Polygon(points) => {
                let edge = |at: usize| [points[at], points[(at + 1) % points.len()]];
                neighbours.edges.extend((0..points.len()).map(edge));
            }
            Curve::Circle { center, radius, .. } => neighbours.circles.push((*center, *radius)),
        }
    }
    let step = 0.25 * field.smallest().max(floor);
    let divide = |curve: &&Curve| match curve {
        Curve::Polygon(points) => polygon(&neighbours, field, step, points),
        Curve::Circle { center, radius, .. } => circle(&neighbours, field, step, *center, *radius),
    };
    curves.iter().map(divide).collect()
}
