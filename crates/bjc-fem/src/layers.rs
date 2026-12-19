// BoltJointCheck - crates/bjc-fem/src/layers.rs
// Heights of the layers of a body and the bounds they share with the plan.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The mesh check bounds the ratio of the longest edge of an element to its
//! smallest height at 40. An element over a plan triangle with the longest
//! edge e and the smallest height a in a layer of the height H has the
//! ratio e/H where the layer is low and H/a where it is high. The layers
//! and the plan therefore bound each other: the plan keeps its edges below
//! `FLAT` times the lowest layer, and a body gets as many layers as keep
//! them below `TALL` times the smallest height of its plan triangles.

use bjc_core::adjoining::span as adjoining_span;
use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;

use crate::plan::Plan;

/// Largest edge length of the mesh over the height of the lowest layer.
/// The longest edge of a plan triangle reaches about 2.2 times the edge
/// length, which leaves the ratio e/H below 27.
pub const FLAT: f64 = 12.0;
/// Largest height of a layer over the smallest height of a plan triangle.
/// Where this bound governs, the aspect of the worst element is H/a within
/// one percent (29.6 to 30.0 measured at a bound of 30); 36 leaves a tenth
/// of the bound of the check as margin.
pub const TALL: f64 = 36.0;
/// Largest number of layers between two breaks.
const LAYERS: f64 = 400.0;

/// Heights at which the layers of a body have to end: bottom, top and the
/// counterbore floors between them, ascending.
fn breaks(bottom: f64, top: f64, floors: &[f64]) -> Vec<f64> {
    let mut breaks = vec![bottom, top];
    breaks.extend(
        floors
            .iter()
            .copied()
            .filter(|floor| *floor > bottom && *floor < top),
    );
    breaks.sort_by(f64::total_cmp);
    breaks.dedup_by(|second, first| (*second - *first).abs() < 1e-9 * (top - bottom));
    breaks
}

/// Number of layers between two breaks for the wanted layer height: `least`
/// at least through a body without a floor, one between floors.
fn count(span: f64, layer: f64, plain: bool, least: usize) -> f64 {
    let least = if plain { least.max(1) as f64 } else { 1.0 };
    (span / layer).round().clamp(least, LAYERS)
}

/// Heights of the node levels of a body between `bottom` and `top` with a
/// level at every counterbore floor. No layer is higher than `highest`; a
/// body without a floor gets `least` layers at least.
pub fn levels(span: [f64; 2], floors: &[f64], layer: f64, highest: f64, least: usize) -> Vec<f64> {
    let [bottom, top] = span;
    let breaks = breaks(bottom, top, floors);
    let plain = breaks.len() == 2;
    let mut heights = vec![bottom];
    for span in breaks.windows(2) {
        let height = span[1] - span[0];
        let needed = (height / highest).ceil().min(LAYERS);
        let count = count(height, layer, plain, least).max(needed) as usize;
        for step in 1..=count {
            heights.push(span[0] + height * step as f64 / count as f64);
        }
    }
    heights
}

/// Height of the lowest layer the stack gets for the wanted layer height
/// and `least` layers at least through a body without a floor.
pub fn lowest_layer(joint: &Joint, layer: f64, least: usize) -> f64 {
    let spans = stack_layers(joint);
    let mut lowest = f64::MAX;
    for (body, span) in spans.iter().enumerate() {
        let last = body + 1 == spans.len();
        let floor = |index: usize| {
            let sunk = joint.fasteners[index].counterbore;
            sunk.map(|sink| span[1] - sink.depth)
        };
        let mut floors: Vec<f64> = joint
            .used_fasteners()
            .into_iter()
            .filter(|_| last)
            .filter_map(floor)
            .collect();
        if last {
            floors.extend(crate::cone::heights(joint));
        }
        let breaks = breaks(span[0], span[1], &floors);
        let plain = breaks.len() == 2;
        for part in breaks.windows(2) {
            let height = part[1] - part[0];
            lowest = lowest.min(height / count(height, layer, plain, least));
        }
        if let Some(reach) = adjoining_span(joint, body) {
            let height = reach[1] - reach[0];
            lowest = lowest.min(height / count(height, layer, true, least));
        }
    }
    lowest
}

/// Smallest height of the plan triangles of a body.
pub fn smallest_height(plan: &Plan, members: &[usize]) -> f64 {
    let height = |triangle: &usize| {
        let [a, b, c] = plan.triangles[*triangle].map(|corner| plan.points[corner]);
        let edge = |from: [f64; 2], to: [f64; 2]| (to[0] - from[0]).hypot(to[1] - from[1]);
        let longest = edge(a, b).max(edge(b, c)).max(edge(c, a));
        2.0 * plan.area(*triangle) / longest
    };
    members.iter().map(height).fold(f64::MAX, f64::min)
}
