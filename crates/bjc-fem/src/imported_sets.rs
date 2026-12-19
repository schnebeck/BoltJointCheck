// BoltJointCheck - crates/bjc-fem/src/imported_sets.rs
// Node sets of a mesh read from a file, found by the geometry of the joint:
// bearing rings and thread walls of the bolts, free faces of the bodies.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use bjc_core::adjoining::{side, span, Outline, Side};
use bjc_core::geometry::stack_layers;
use bjc_core::model::{Joint, ShapeKind};

use crate::bolt_sets::engagement;
use crate::cone::{bearing_nodes, Fitted};
use crate::mesh::{BodyFaces, BoltSets, Mesh};

/// Distance in mm within which a node lies on a plane or a flat wall.
const TOLERANCE: f64 = 1e-4;
/// Share of the radius within which a node lies on the round wall of a
/// hole. Polygons of few sides with the area of their circle put their
/// corners outside it, by some per cent for eight sides, and the inner
/// points of the wall a little farther out.
const HOLE_BAND: f64 = 0.15;
/// Share of the radius within which a node lies on a round outline; large
/// circles have many sides close to the circle.
const OUTLINE_BAND: f64 = 0.03;
/// Largest share of the normal along the bolt axis of a wall face.
const STEEP: f64 = 0.2;

/// Corners of the four faces of an element and their mid-side slots.
const FACES: [[usize; 6]; 4] = [
    [0, 1, 2, 4, 5, 6],
    [0, 1, 3, 4, 8, 7],
    [1, 2, 3, 5, 9, 8],
    [0, 2, 3, 6, 9, 7],
];

fn plan_distance(node: [f64; 3], center: [f64; 2]) -> f64 {
    (node[0] - center[0]).hypot(node[2] - center[1])
}

/// Faces of the body that no other of its elements shares, as six nodes.
pub(crate) fn boundary(mesh: &Mesh, body: usize) -> Vec<[usize; 6]> {
    let mut seen: HashMap<[usize; 3], ([usize; 6], usize)> = HashMap::new();
    for element in &mesh.elements[mesh.bodies[body].elements.clone()] {
        for face in FACES {
            let nodes = face.map(|slot| element[slot]);
            let mut key = [nodes[0], nodes[1], nodes[2]];
            key.sort_unstable();
            seen.entry(key).or_insert((nodes, 0)).1 += 1;
        }
    }
    seen.into_values()
        .filter(|(_, count)| *count == 1)
        .map(|(nodes, _)| nodes)
        .collect()
}

/// Nodes of the boundary faces whose three corners pass the test and whose
/// centre passes the second test.
pub(crate) fn faces_on(
    faces: &[[usize; 6]],
    mesh: &Mesh,
    corner: impl Fn([f64; 3]) -> bool,
    centre: impl Fn([f64; 3]) -> bool,
) -> Vec<usize> {
    let mut found = Vec::new();
    for face in faces {
        let corners = [face[0], face[1], face[2]].map(|node| mesh.nodes[node]);
        let middle = [0, 1, 2].map(|axis| corners.iter().map(|node| node[axis]).sum::<f64>() / 3.0);
        if corners.iter().all(|node| corner(*node)) && centre(middle) {
            found.extend(face);
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// Whether the face stands upright, its normal nearly across the bolt axis.
fn upright(mesh: &Mesh, face: &[usize; 6]) -> bool {
    let [a, b, c] = [face[0], face[1], face[2]].map(|node| mesh.nodes[node]);
    let u = [0, 1, 2].map(|axis| b[axis] - a[axis]);
    let v = [0, 1, 2].map(|axis| c[axis] - a[axis]);
    let normal = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = normal.iter().map(|part| part * part).sum::<f64>().sqrt();
    length > 0.0 && normal[1].abs() < STEEP * length
}

/// The upright faces among the boundary faces.
fn walls(mesh: &Mesh, faces: &[[usize; 6]]) -> Vec<[usize; 6]> {
    faces
        .iter()
        .filter(|face| upright(mesh, face))
        .copied()
        .collect()
}

/// Nodes of the boundary faces in the plane `y` with their centre within
/// `radius` of `center`.
fn ring(mesh: &Mesh, body: usize, y: f64, center: [f64; 2], radius: f64) -> Vec<usize> {
    let faces = boundary(mesh, body);
    let level = |node: [f64; 3]| (node[1] - y).abs() < TOLERANCE;
    faces_on(&faces, mesh, level, |middle| {
        plan_distance(middle, center) <= radius
    })
}

pub(crate) fn bolt_sets(mesh: &Mesh, joint: &Joint) -> Vec<BoltSets> {
    let layers = stack_layers(joint);
    let last = mesh.bodies.len() - 1;
    let with_nut = joint.assembly.has_nut();
    let mut sets = Vec::new();
    for bolt in joint.bolts() {
        let kind = &joint.fasteners[bolt.fastener];
        let center = [bolt.x, bolt.z];
        let hole = kind.hole_diameter / 2.0;
        // A head in a counterbore bears on its floor, a countersunk head on
        // the cone of its countersink.
        let sunk = kind.counterbore.map_or(0.0, |bore| bore.depth);
        let top = layers[last][1];
        let head = match kind.cone() {
            Some(cone) => {
                let fitted = Fitted {
                    cone,
                    center,
                    scale: 1.0,
                };
                bearing_nodes(mesh, last, &fitted, top)
            }
            None => ring(mesh, last, top - sunk, center, kind.head_diameter / 2.0),
        };
        let mut set = BoltSets {
            head,
            walls: vec![Vec::new(); mesh.bodies.len()],
            ..BoltSets::default()
        };
        if with_nut {
            let bearing = kind.nut.bearing_diameter / 2.0;
            set.nut = ring(mesh, 0, layers[0][0], center, bearing);
        } else {
            let depth = engagement(joint, bolt.fastener);
            let faces = walls(mesh, &boundary(mesh, 0));
            let wall =
                |node: [f64; 3]| (plan_distance(node, center) - hole).abs() < HOLE_BAND * hole;
            let wall_nodes = faces_on(&faces, mesh, wall, |_| true);
            let engaged = |node: &usize| mesh.nodes[*node][1] >= -depth * (1.0 + 1e-9);
            set.thread = wall_nodes.into_iter().filter(engaged).collect();
        }
        sets.push(set);
    }
    sets
}

/// Whether the plan point lies on the outline.
fn on(outline: &Outline, point: [f64; 2]) -> bool {
    let band = match outline {
        Outline::Circle { radius, .. } => OUTLINE_BAND * radius,
        _ => TOLERANCE,
    };
    outline.distance(point) + outline.depth(point) < band
}

pub(crate) fn body_faces(mesh: &Mesh, joint: &Joint) -> Vec<BodyFaces> {
    let layers = stack_layers(joint);
    let count = joint.bodies.len();
    let mut found = Vec::new();
    for (index, body) in joint.bodies.iter().enumerate() {
        let faces = boundary(mesh, index);
        let [bottom, top] = layers[index];
        let within = |y: f64, low: f64, high: f64| y > low - TOLERANCE && y < high + TOLERANCE;
        let plan = |node: [f64; 3]| [node[0], node[2]];
        let center = [body.x, body.z];
        let outer = match body.shape {
            ShapeKind::Rectangle => Outline::Rectangle {
                center,
                half: [body.size_a / 2.0, body.size_b / 2.0],
            },
            ShapeKind::Disc | ShapeKind::Ring => Outline::Circle {
                center,
                radius: body.size_a / 2.0,
            },
        };
        let structure = body.adjoining.zip(span(joint, index));
        let under = |middle: [f64; 3]| {
            structure.is_some_and(|(adjoining, _)| {
                adjoining.outer(body.shape).depth(plan(middle)) > TOLERANCE
                    && adjoining
                        .inner(body.shape)
                        .is_none_or(|inner| inner.distance(plan(middle)) > TOLERANCE)
            })
        };
        let plane = |y: f64| move |node: [f64; 3]| (node[1] - y).abs() < TOLERANCE;
        let upright_faces = walls(mesh, &faces);
        let lateral = |outline: Outline, low: f64, high: f64| {
            let test = move |node: [f64; 3]| within(node[1], low, high) && on(&outline, plan(node));
            faces_on(&upright_faces, mesh, test, |_| true)
        };
        let mut set = BodyFaces {
            bottom: faces_on(&faces, mesh, plane(bottom), |middle| !under(middle)),
            top: faces_on(&faces, mesh, plane(top), |middle| !under(middle)),
            outer: lateral(outer, bottom, top),
            ..BodyFaces::default()
        };
        if body.shape == ShapeKind::Ring {
            let radius = body.size_b / 2.0;
            set.bore = lateral(Outline::Circle { center, radius }, bottom, top);
        }
        if let Some((adjoining, [low, high])) = structure {
            let end = if side(index, count) == Some(Side::Below) {
                low
            } else {
                high
            };
            set.end = faces_on(&faces, mesh, plane(end), |_| true);
            set.adjoining_outer = lateral(adjoining.outer(body.shape), low, high);
            if let Some(inner) = adjoining.inner(body.shape) {
                set.adjoining_inner = lateral(inner, low, high);
            }
        }
        found.push(set);
    }
    found
}
