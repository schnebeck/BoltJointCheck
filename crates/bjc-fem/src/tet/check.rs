// BoltJointCheck - crates/bjc-fem/src/tet/check.rs
// Measures of the surface mesh: shared interface faces and coupling rings.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{HashMap, HashSet};

use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;

use crate::bolt_sets::engagement;
use crate::outline::distance;
use crate::tet::level::Level;
use crate::tet::quality::{corners, length, sub};
use crate::tet::shell::{Face, Part, Shell};
use crate::tet::surface::Surface;

fn level_set(surface: &Surface, shell: &Shell, face: Face, height: f64) -> HashSet<[usize; 3]> {
    let at_height = |triangle: &&[usize; 3]| {
        triangle
            .iter()
            .all(|point| surface.points[*point][1] == height)
    };
    let picked = shell
        .triangles
        .iter()
        .zip(&shell.faces)
        .filter(|(_, kind)| **kind == face);
    picked
        .map(|(triangle, _)| triangle)
        .filter(at_height)
        .map(|triangle| sorted(*triangle))
        .collect()
}

fn sorted(mut triangle: [usize; 3]) -> [usize; 3] {
    triangle.sort_unstable();
    triangle
}

/// Incentre of the triangle in the plan: the point farthest inside it.
fn centre(surface: &Surface, triangle: &[usize; 3]) -> [f64; 2] {
    let points = corners(surface, *triangle);
    let sides = [1, 2, 0].map(|at| length(sub(points[at], points[(at + 1) % 3])));
    let perimeter: f64 = sides.iter().sum();
    [0, 2].map(|axis| (0..3).map(|at| sides[at] * points[at][axis]).sum::<f64>() / perimeter)
}

/// The probe of the level area a shell triangle at the height of the level
/// belongs to; the level judged every face by these probes.
fn probes<'a>(
    surface: &'a Surface,
    plane: &'a Level,
) -> impl Fn(&[usize; 3]) -> Option<[f64; 2]> + 'a {
    let bits = |point: [f64; 2]| point.map(f64::to_bits);
    let vertices: HashMap<[u64; 2], usize> = plane
        .points
        .iter()
        .enumerate()
        .map(|(index, point)| (bits(*point), index))
        .collect();
    let triangles: HashMap<[usize; 3], usize> = plane
        .triangles
        .iter()
        .enumerate()
        .map(|(index, triangle)| (sorted(*triangle), index))
        .collect();
    move |triangle: &[usize; 3]| {
        let mut corners = [0; 3];
        for (at, point) in triangle.iter().enumerate() {
            let [x, _, z] = surface.points[*point];
            corners[at] = *vertices.get(&bits([x, z]))?;
        }
        let index = triangles.get(&sorted(corners))?;
        Some(plane.probes[plane.areas[*index]])
    }
}

/// Triangles of the interfaces between neighbouring bodies that only one of
/// the two bodies carries although both cover their level area.
pub fn interface_mismatches(surface: &Surface, joint: &Joint) -> usize {
    let spans = stack_layers(joint);
    let body = |index: usize| {
        surface
            .shells
            .iter()
            .find(|shell| shell.part == Part::Body(index))
    };
    let mut mismatches = 0;
    for lower in 0..spans.len().saturating_sub(1) {
        let (Some(below), Some(above)) = (body(lower), body(lower + 1)) else {
            continue;
        };
        let height = spans[lower][1];
        let tops = level_set(surface, below, Face::Top, height);
        let bottoms = level_set(surface, above, Face::Bottom, height);
        let Some(plane) = surface.levels.iter().find(|plane| plane.height == height) else {
            continue;
        };
        let probe = probes(surface, plane);
        let covered = |set: &HashSet<[usize; 3]>, other: usize| {
            let in_other = |triangle: &&[usize; 3]| {
                let point = probe(triangle).unwrap_or_else(|| centre(surface, triangle));
                surface.shapes.in_body(other, point)
            };
            set.iter().filter(in_other).cloned().collect::<HashSet<_>>()
        };
        mismatches += covered(&tops, lower + 1)
            .symmetric_difference(&covered(&bottoms, lower))
            .count();
    }
    mismatches
}

/// Coupling sets of every bolt as triangle counts: head bearing ring, nut
/// bearing ring and engaged thread wall.
pub fn couplings(surface: &Surface, joint: &Joint) -> Vec<[usize; 3]> {
    let last = joint.bodies.len() - 1;
    let body = |index: usize| {
        surface
            .shells
            .iter()
            .find(|shell| shell.part == Part::Body(index))
    };
    let placed = joint.bolts();
    let mut result = Vec::new();
    for (index, rings) in surface.frame.bolts.iter().enumerate() {
        let count = |shell: Option<&Shell>, face: Face, test: &dyn Fn(&[usize; 3]) -> bool| {
            let Some(shell) = shell else { return 0 };
            let picked = shell
                .triangles
                .iter()
                .zip(&shell.faces)
                .filter(|(_, kind)| **kind == face);
            picked.filter(|(triangle, _)| test(triangle)).count()
        };
        let under = |ring: &crate::outline::Ring, triangle: &[usize; 3]| {
            let center = centre(surface, triangle);
            ring.contains(center) && !rings.hole.contains(center)
        };
        let head = count(body(last), Face::Top, &|triangle| {
            under(&rings.head, triangle)
        });
        let nut = match joint.assembly.has_nut() {
            true => count(body(0), Face::Bottom, &|triangle| {
                under(rings.nut_ring(), triangle)
            }),
            false => 0,
        };
        let end = -engagement(joint, placed[index].fastener);
        let near = 1.2 * rings.hole.radius;
        let thread = |triangle: &[usize; 3]| {
            let on_wall = |point: &usize| {
                distance(
                    [surface.points[*point][0], surface.points[*point][2]],
                    rings.hole.center,
                ) <= near
            };
            triangle.iter().all(on_wall)
                && triangle
                    .iter()
                    .all(|point| surface.points[*point][1] >= end)
        };
        let threads = match joint.assembly.has_nut() {
            true => 0,
            false => count(body(0), Face::Wall, &thread),
        };
        result.push([head, nut, threads]);
    }
    result
}
