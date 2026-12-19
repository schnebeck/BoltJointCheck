// BoltJointCheck - crates/bjc-fem/src/outline.rs
// Closed polygons in the plan: circles, rectangles, area and containment.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

pub type Point = [f64; 2];

/// Number of segments of a circle whose chords are about `edge` long: a
/// multiple of four of at least `least` and at most 720; 720 bounds
/// `least` as well.
pub fn segments(radius: f64, edge: f64, least: usize) -> usize {
    let wanted = (2.0 * PI * radius / edge).ceil();
    let bounded = wanted.max(least as f64).min(720.0) as usize;
    bounded.div_ceil(4) * 4
}

/// Corner radius of the regular polygon that has the area of the circle.
pub fn corner_radius(radius: f64, count: usize) -> f64 {
    let step = 2.0 * PI / count as f64;
    radius * (step / step.sin()).sqrt()
}

/// Regular polygon with the area of the circle, counter-clockwise from angle
/// zero. Its corners lie slightly outside the circle, its edges cut it, so
/// cross sections and bearing areas keep their size on every mesh.
pub fn circle(center: Point, radius: f64, count: usize) -> Vec<Point> {
    let reach = corner_radius(radius, count);
    let corner = |index: usize| {
        let angle = 2.0 * PI * index as f64 / count as f64;
        [
            center[0] + reach * angle.cos(),
            center[1] + reach * angle.sin(),
        ]
    };
    (0..count).map(corner).collect()
}

pub fn rectangle(center: Point, half: Point) -> Vec<Point> {
    vec![
        [center[0] - half[0], center[1] - half[1]],
        [center[0] + half[0], center[1] - half[1]],
        [center[0] + half[0], center[1] + half[1]],
        [center[0] - half[0], center[1] + half[1]],
    ]
}

/// Signed area of the polygon; positive for a counter-clockwise loop.
pub fn area(polygon: &[Point]) -> f64 {
    let count = polygon.len();
    let cross = |index: usize| {
        let from = polygon[index];
        let to = polygon[(index + 1) % count];
        from[0] * to[1] - to[0] * from[1]
    };
    (0..count).map(cross).sum::<f64>() / 2.0
}

/// Whether the point lies inside the polygon, by counting the crossings of a
/// ray along the first axis.
pub fn contains(polygon: &[Point], point: Point) -> bool {
    let count = polygon.len();
    let mut inside = false;
    for index in 0..count {
        let from = polygon[index];
        let to = polygon[(index + 1) % count];
        let spans = (from[1] > point[1]) != (to[1] > point[1]);
        if !spans {
            continue;
        }
        let along = (point[1] - from[1]) / (to[1] - from[1]);
        let crossing = from[0] + along * (to[0] - from[0]);
        if point[0] < crossing {
            inside = !inside;
        }
    }
    inside
}

pub fn distance(first: Point, second: Point) -> f64 {
    (first[0] - second[0]).hypot(first[1] - second[1])
}

pub fn middle(first: Point, second: Point) -> Point {
    [(first[0] + second[0]) / 2.0, (first[1] + second[1]) / 2.0]
}

/// Circle of the plan with the polygon that stands for it in the mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct Ring {
    pub center: Point,
    /// Radius of the circle.
    pub radius: f64,
    /// Radius of the polygon corners.
    pub reach: f64,
    pub points: Vec<Point>,
}

impl Ring {
    pub fn new(center: Point, radius: f64, count: usize) -> Ring {
        Ring {
            center,
            radius,
            reach: corner_radius(radius, count),
            points: circle(center, radius, count),
        }
    }

    /// Fast test by the radius first, exact test by the polygon after it.
    pub fn contains(&self, point: Point) -> bool {
        distance(self.center, point) <= self.reach && contains(&self.points, point)
    }

    pub fn area(&self) -> f64 {
        area(&self.points)
    }
}
