// BoltJointCheck - crates/bjc-fem/src/tet/level.rs
// Graded triangulation of the plan at one height of the joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every height at which a body or a structure begins or ends gets one
//! triangulation of the curves of all faces there, graded by the size field
//! at that height. Faces of two parts at one height are subsets of it and
//! share its points.
//!
//! The constrained edges cut the triangles into areas that lie wholly in or
//! out of every face. Each area is judged once, at the incentre of its
//! roundest triangle: that point lies well inside the area, away from the
//! difference between a circle and its polygon.

use std::collections::HashMap;

use crate::finding::Finding;
use crate::outline::{distance, Point};
use crate::tet::cloud::Cloud;
use crate::tet::curves::Curve;
use crate::tet::field::Field;
use crate::tet::loops::divided;

#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub height: f64,
    pub points: Vec<Point>,
    /// Counterclockwise in the plan (x, z).
    pub triangles: Vec<[usize; 3]>,
    /// Area of every triangle.
    pub areas: Vec<usize>,
    /// A point well inside every area.
    pub probes: Vec<Point>,
}

fn find(parents: &mut [usize], mut at: usize) -> usize {
    while parents[at] != at {
        parents[at] = parents[parents[at]];
        at = parents[at];
    }
    at
}

/// Incentre and inradius of the triangle.
fn incircle(corners: [Point; 3]) -> (Point, f64) {
    let sides = [1, 2, 0].map(|at| distance(corners[at], corners[(at + 1) % 3]));
    let perimeter: f64 = sides.iter().sum();
    let [a, b, c] = corners;
    let twice = ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
    let center =
        [0, 1].map(|axis| (0..3).map(|at| sides[at] * corners[at][axis]).sum::<f64>() / perimeter);
    (center, twice / perimeter)
}

/// The level at the height; `inside` tells the material of its faces and
/// `floor` bounds the smallest spacing and triangle.
/// Inradius, as share of the floor, below which a triangle has no area: the
/// triangulation spans the hull with such triangles where points along a
/// straight outer edge lie a rounding error off their line. They belong
/// to no face.
const FLAT: f64 = 1e-6;
/// Share of the step by which the seed grid moves per step of height.
const GOLDEN: f64 = 0.618_033_988_75;

pub fn level(
    curves: &[&Curve],
    field: &Field,
    height: f64,
    floor: f64,
    inside: &dyn Fn(Point) -> bool,
) -> Result<Level, Finding> {
    let mut cloud = Cloud::default();
    for points in divided(curves, curves, field, height, floor) {
        cloud.polyline(&points, true)?;
    }
    let size = |point: Point| field.size_at([point[0], height, point[1]]);
    let step = field.largest();
    let phase = (height / step * GOLDEN).rem_euclid(1.0);
    cloud.grade(&size, inside, step, phase)?;
    let mut mesh = cloud.finish(floor)?;
    let flat = |triangle: &[usize; 3]| {
        let (_, radius) = incircle(triangle.map(|corner| mesh.points[corner]));
        radius <= FLAT * floor
    };
    let kept: Vec<[usize; 3]> = mesh
        .triangles
        .iter()
        .filter(|t| !flat(t))
        .copied()
        .collect();
    mesh.triangles = kept;
    let mut sides: HashMap<[usize; 2], Vec<usize>> = HashMap::new();
    for (index, [a, b, c]) in mesh.triangles.iter().enumerate() {
        for [one, two] in [[*a, *b], [*b, *c], [*c, *a]] {
            sides
                .entry([one.min(two), one.max(two)])
                .or_default()
                .push(index);
        }
    }
    for edge in &mesh.constrained {
        sides.remove(edge);
    }
    let mut parents: Vec<usize> = (0..mesh.triangles.len()).collect();
    for pair in sides.values().filter(|pair| pair.len() == 2) {
        let (one, two) = (find(&mut parents, pair[0]), find(&mut parents, pair[1]));
        parents[one] = two;
    }
    let mut numbers: HashMap<usize, usize> = HashMap::new();
    let mut best: Vec<(f64, Point)> = Vec::new();
    let mut areas = Vec::with_capacity(mesh.triangles.len());
    for (index, triangle) in mesh.triangles.iter().enumerate() {
        let root = find(&mut parents, index);
        let next = numbers.len();
        let number = *numbers.entry(root).or_insert(next);
        if number == best.len() {
            best.push((-1.0, [0.0, 0.0]));
        }
        let (center, radius) = incircle(triangle.map(|corner| mesh.points[corner]));
        if radius > best[number].0 {
            best[number] = (radius, center);
        }
        areas.push(number);
    }
    Ok(Level {
        height,
        points: mesh.points,
        triangles: mesh.triangles,
        areas,
        probes: best.into_iter().map(|(_, center)| center).collect(),
    })
}
