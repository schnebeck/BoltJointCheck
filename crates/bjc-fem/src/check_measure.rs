// BoltJointCheck - crates/bjc-fem/src/check_measure.rs
// Mesh check, part two: volumes, bearing areas, element shape and interface pairs.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use bjc_core::model::{Joint, ShapeKind};

use crate::check_topology::corners;
use crate::extrude::volume6;
use crate::finding::Finding;
use crate::mesh::Mesh;
use crate::outline::area;

/// Relative tolerance of meshed volume and bearing area against the values
/// of the polygons that stand for the circles.
pub const MEASURE_TOLERANCE: f64 = 1e-8;
/// Smallest angle of a plan triangle, in degrees.
pub const ANGLE_BOUND: f64 = 10.0;
/// Largest ratio of longest edge to smallest height of an element.
pub const ASPECT_BOUND: f64 = 40.0;
/// Largest distance of paired interface nodes relative to the mesh size.
pub const PAIR_TOLERANCE: f64 = 1e-9;

fn length(first: [f64; 3], second: [f64; 3]) -> f64 {
    let square = |axis: usize| (first[axis] - second[axis]).powi(2);
    (square(0) + square(1) + square(2)).sqrt()
}

pub fn longest_edge(points: [[f64; 3]; 4]) -> f64 {
    let pairs = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    pairs
        .iter()
        .map(|(first, second)| length(points[*first], points[*second]))
        .fold(0.0, f64::max)
}

fn face_area(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let [u, v] = [b, c].map(|to| [to[0] - a[0], to[1] - a[1], to[2] - a[2]]);
    let cross = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    (cross[0].powi(2) + cross[1].powi(2) + cross[2].powi(2)).sqrt() / 2.0
}

/// Longest edge over smallest height of a tetrahedron; 1.22 for the regular one.
pub fn aspect(points: [[f64; 3]; 4]) -> f64 {
    let [a, b, c, d] = points;
    let largest = [
        face_area(a, b, c),
        face_area(a, b, d),
        face_area(b, c, d),
        face_area(a, c, d),
    ];
    let largest = largest.into_iter().fold(0.0, f64::max);
    longest_edge(points) * 2.0 * largest / volume6(points)
}

fn plan_area(mesh: &Mesh, body: usize) -> f64 {
    let region = &mesh.frame.regions[body];
    let bore = region.bore.as_ref().map_or(0.0, |bore| bore.area());
    let holes: f64 = region
        .bolts
        .iter()
        .map(|bolt| mesh.frame.bolts[*bolt].hole.area())
        .sum();
    area(&region.outer) - bore - holes
}

/// Volume the body has with its circles as the polygons of the mesh (`true`)
/// or as true circles (`false`).
pub fn expected_volume(mesh: &Mesh, joint: &Joint, body: usize, polygons: bool) -> f64 {
    let region = &mesh.frame.regions[body];
    let part = &joint.bodies[body];
    let disc = |radius: f64, polygon: f64| {
        if polygons {
            polygon
        } else {
            PI * radius * radius
        }
    };
    let base = match (polygons, part.shape) {
        (true, _) => plan_area(mesh, body),
        (false, shape) => {
            let outer = match shape {
                ShapeKind::Rectangle => part.size_a * part.size_b,
                ShapeKind::Disc => PI * part.size_a.powi(2) / 4.0,
                ShapeKind::Ring => PI * (part.size_a.powi(2) - part.size_b.powi(2)) / 4.0,
            };
            let holes: f64 = region
                .bolts
                .iter()
                .map(|bolt| PI * mesh.frame.bolts[*bolt].hole.radius.powi(2))
                .sum();
            outer - holes
        }
    };
    let last = body + 1 == mesh.bodies.len();
    let sunk = |bolt: &usize| {
        let rings = &mesh.frame.bolts[*bolt];
        let cut = |bore: &(crate::outline::Ring, f64)| {
            let ring =
                disc(bore.0.radius, bore.0.area()) - disc(rings.hole.radius, rings.hole.area());
            ring * bore.1
        };
        // The polygons of the fitted cone keep the areas of its circles.
        let cone = rings.cone.filter(|_| last);
        let countersink = cone.map_or(0.0, |cone| cone.removed_volume());
        rings.counterbore.as_ref().filter(|_| last).map_or(0.0, cut) + countersink
    };
    // An adjoining structure adds its cross-section times its height.
    let structure = match (&region.adjoining, part.adjoining) {
        (Some(loops), Some(given)) if polygons => loops.area() * given.height,
        (Some(_), Some(given)) => given.area(part.shape) * given.height,
        _ => 0.0,
    };
    // A ring groove removes its opening times its depth.
    let groove = part
        .groove
        .map_or(0.0, |groove| groove.area() * groove.depth);
    base * part.thickness - region.bolts.iter().map(sunk).sum::<f64>() + structure - groove
}

/// Meshed volume of every body against the volume of its polygons. The
/// result lists the difference to the volume with true circles.
pub fn volumes(mesh: &Mesh, joint: &Joint) -> Result<Vec<f64>, Finding> {
    let mut effects = Vec::new();
    for (body, part) in mesh.bodies.iter().enumerate() {
        let found: f64 = part
            .elements
            .clone()
            .map(|element| volume6(corners(mesh, element)) / 6.0)
            .sum();
        let expected = expected_volume(mesh, joint, body, true);
        if (found - expected).abs() > MEASURE_TOLERANCE * expected.abs() {
            return Err(Finding::Volume {
                body,
                expected,
                found,
            });
        }
        let round = expected_volume(mesh, joint, body, false);
        effects.push((found - round) / round);
    }
    Ok(effects)
}

fn smallest_angle(points: [[f64; 2]; 3]) -> f64 {
    let angle = |at: usize| {
        let [here, first, second] = [points[at], points[(at + 1) % 3], points[(at + 2) % 3]];
        let [u, v] = [first, second].map(|to| [to[0] - here[0], to[1] - here[1]]);
        (u[0] * v[1] - u[1] * v[0])
            .abs()
            .atan2(u[0] * v[0] + u[1] * v[1])
            .to_degrees()
    };
    angle(0).min(angle(1)).min(angle(2))
}

/// Smallest plan angle and largest element aspect; both have to keep their bound.
pub fn shapes(mesh: &Mesh) -> Result<(f64, f64), Finding> {
    let mut angle = 180.0_f64;
    for triangle in mesh.plan.members.iter().flatten() {
        let points = mesh.plan.triangles[*triangle].map(|corner| mesh.plan.points[corner]);
        angle = angle.min(smallest_angle(points));
    }
    if angle < ANGLE_BOUND {
        return Err(Finding::PlanAngle {
            found: angle,
            bound: ANGLE_BOUND,
        });
    }
    let mut worst = 0.0_f64;
    for element in 0..mesh.elements.len() {
        let found = aspect(corners(mesh, element));
        if !found.is_finite() || found > ASPECT_BOUND {
            return Err(Finding::Aspect {
                element,
                found,
                bound: ASPECT_BOUND,
            });
        }
        worst = worst.max(found);
    }
    Ok((angle, worst))
}

/// Paired interface nodes lie at the same place, and bodies that follow each
/// other share at least one triangle.
pub fn pairs(mesh: &Mesh, size: f64) -> Result<(), Finding> {
    for (interface, sides) in mesh.interfaces.iter().enumerate() {
        let apart = |pair: &[usize; 2]| {
            length(mesh.nodes[pair[0]], mesh.nodes[pair[1]]) > PAIR_TOLERANCE * size
        };
        if sides.pairs.is_empty() || sides.pairs.iter().any(apart) {
            return Err(Finding::InterfacePair { interface });
        }
    }
    Ok(())
}
