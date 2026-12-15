// MCalc - crates/mcalc-app/src/ui/scene.rs
// Solids of a joint for the 3D view: bodies, bolts with head and nut.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Bodies are stacked along y as in the calculation: the first one ends at
//! the interface plane y = 0, the others follow above it. A bolt runs through
//! the whole stack and through the holes drawn into the bodies. Its head sits
//! on top; a through-bolt joint also shows the nut below the stack.

use mcalc_core::assembly::HeadKind;
use mcalc_core::data::{fastener::head_height, heads, parts};
use mcalc_core::fastener::Fastener;
use mcalc_core::fittings::Washer;
use mcalc_core::geometry::{body_bounds, stack_layers};
use mcalc_core::model::{Body, Bolt, Joint, ShapeKind};

use super::solid::{cuboid, pillar, tube, Pillar, Solid, Tint};
use super::{
    bolt_marks, canvas, load_marks, scene_adjoining, scene_bores, scene_groove, scene_head,
};

const ROUND_SIDES: usize = 40;
const SHANK_SIDES: usize = 14;
const HEXAGON_SIDES: usize = 6;
/// Heights of head and nut in bolt diameters for a size that the product
/// standards do not list.
const HEAD_HEIGHT: f64 = 0.65;
const NUT_HEIGHT: f64 = 0.8;
/// Head width in bolt diameters while no width is known.
const HEAD_FALLBACK: f64 = 1.5;
/// Ratio of the width across corners to the width across flats of a hexagon.
const ACROSS_CORNERS: f64 = 1.1547;
const BOLT_TINT: Tint = [176, 184, 196, 255];
/// Smallest mark unit in mm, for a joint that is a single point.
const SMALLEST_UNIT: f64 = 10.0;
const WASHER_TINT: Tint = [214, 196, 150, 255];

pub struct BoltMark {
    /// Centre of the upper head face.
    pub top: [f64; 3],
    pub name: String,
}

pub struct Scene {
    /// Translucent bodies in the order of the stack, each followed by its
    /// adjoining structure.
    pub bodies: Vec<Solid>,
    /// Opaque parts of the bolts: shanks, heads and nuts.
    pub bolts: Vec<Solid>,
    pub marks: Vec<BoltMark>,
    /// Centre and radius of a sphere that holds everything drawn.
    pub center: [f64; 3],
    pub radius: f64,
    /// Length in mm that the sizes of the marks refer to: the radius of
    /// the sphere about the solids and the points of the loads.
    pub mark_unit: f64,
}

fn body(body: &Body, layer: [f64; 2], fill: Tint) -> Solid {
    let round = Pillar {
        x: body.x,
        z: body.z,
        radius: body.size_a / 2.0,
        low: layer[0],
        high: layer[1],
        sides: ROUND_SIDES,
    };
    match body.shape {
        ShapeKind::Rectangle => {
            let outline = body_bounds(body);
            cuboid(
                [outline.min[0], layer[0], outline.min[1]],
                [outline.max[0], layer[1], outline.max[1]],
                fill,
            )
        }
        ShapeKind::Disc => pillar(round, fill),
        ShapeKind::Ring => tube(round, body.size_b / 2.0, fill),
    }
}

/// Head or nut of the width `given`, across flats for a hexagon, between
/// two heights.
fn fitting(bolt: &Bolt, given: f64, hexagon: bool, heights: [f64; 2]) -> Solid {
    let width = if given > bolt.diameter {
        given
    } else {
        HEAD_FALLBACK * bolt.diameter
    };
    let (sides, radius) = if hexagon {
        (HEXAGON_SIDES, width / 2.0 * ACROSS_CORNERS)
    } else {
        (ROUND_SIDES, width / 2.0)
    };
    let shape = Pillar {
        x: bolt.x,
        z: bolt.z,
        radius,
        low: heights[0],
        high: heights[1],
        sides,
    };
    pillar(shape, BOLT_TINT)
}

fn washer(bolt: &Bolt, washer: &Washer, heights: [f64; 2]) -> Solid {
    let shape = Pillar {
        x: bolt.x,
        z: bolt.z,
        radius: washer.outer / 2.0,
        low: heights[0],
        high: heights[1],
        sides: ROUND_SIDES,
    };
    tube(shape, washer.inner / 2.0, WASHER_TINT)
}

/// Shank, washers, head and nut of one bolt. The washers lie on the stack,
/// head and nut on the washers.
fn bolt(joint: &Joint, bolt: &Bolt, stack: [f64; 2]) -> (Vec<Solid>, BoltMark) {
    // A bolt whose type the joint does not hold is drawn with the example type.
    let example = Fastener::example();
    let kind = joint.assembly.joint_kind;
    let fastener = joint.fasteners.get(bolt.fastener).unwrap_or(&example);
    let thickness = |washer: Option<&Washer>| washer.map_or(0.0, |washer| washer.thickness);
    // A counterbore takes the head below the surface of the stack.
    let sunk = fastener.counterbore.map_or(0.0, |bore| bore.depth);
    let seat = stack[1] - sunk;
    let flat_low = seat + thickness(fastener.washer_head.as_ref());
    let d = bolt.diameter;
    let head_kind = fastener.head_kind;
    let flat = [
        flat_low,
        flat_low + head_height(head_kind, d).unwrap_or(HEAD_HEIGHT * d),
    ];
    // The nominal length of a countersunk head counts from its top face.
    let (head, [head_low, head_top], length_start) =
        match scene_head::countersunk(bolt, fastener, stack[1], BOLT_TINT) {
            Some((solid, heights)) => (solid, heights, heights[1]),
            None => {
                let hexagon = head_kind == HeadKind::Hexagon;
                // The bearing face never stands out of the head.
                let standard = heads::head_width(head_kind, d).unwrap_or(0.0);
                let width = standard.max(fastener.head_diameter);
                let solid = fitting(bolt, width, hexagon, flat);
                (solid, flat, flat_low)
            }
        };
    let nut_high = stack[0] - thickness(fastener.nut_washer(kind));
    let shank = Pillar {
        x: bolt.x,
        z: bolt.z,
        radius: bolt.diameter / 2.0,
        // The shank ends where its length ends: in a tapped joint it shows
        // how far the bolt reaches into the thread of the lowest body.
        low: length_start - fastener.bolt_length,
        high: head_low,
        sides: SHANK_SIDES,
    };
    let mut solids = vec![pillar(shank, BOLT_TINT), head];
    if let Some(item) = &fastener.washer_head {
        solids.push(washer(bolt, item, [seat, head_low]));
    }
    if let Some(item) = fastener.nut_washer(kind) {
        solids.push(washer(bolt, item, [nut_high, stack[0]]));
    }
    if kind.has_nut() {
        let height = parts::nut(d).map_or(NUT_HEIGHT * d, |[_, height]| height);
        let nut_low = nut_high - height;
        let width = heads::across_flats(d).unwrap_or(fastener.nut.bearing_diameter);
        solids.push(fitting(bolt, width, true, [nut_low, nut_high]));
    }
    let mark = BoltMark {
        top: [bolt.x, head_top, bolt.z],
        name: bolt.name.clone(),
    };
    (solids, mark)
}

fn enclosing(points: impl Iterator<Item = [f64; 3]>) -> Option<([f64; 3], f64)> {
    let mut span: Option<([f64; 3], [f64; 3])> = None;
    for point in points {
        let (mut low, mut high) = span.unwrap_or((point, point));
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
        span = Some((low, high));
    }
    let (low, high) = span?;
    let center = [
        (low[0] + high[0]) / 2.0,
        (low[1] + high[1]) / 2.0,
        (low[2] + high[2]) / 2.0,
    ];
    let diagonal = (0..3)
        .map(|axis| (high[axis] - low[axis]).powi(2))
        .sum::<f64>();
    Some((center, diagonal.sqrt() / 2.0))
}

/// Solids of the joint, or nothing while the joint has no body, bolt or load.
pub fn build(joint: &Joint) -> Option<Scene> {
    let layers = stack_layers(joint);
    let stack = [
        layers.iter().map(|layer| layer[0]).fold(0.0, f64::min),
        layers.iter().map(|layer| layer[1]).fold(0.0, f64::max),
    ];
    let mut bodies = Vec::new();
    for (index, (item, layer)) in joint.bodies.iter().zip(&layers).enumerate() {
        let tint = canvas::body_tint(index);
        let mut solid = body(item, *layer, tint);
        let holes = scene_bores::patches(joint, index, *layer, tint);
        let groove = scene_groove::patches(item, *layer, tint);
        solid.patches.extend(holes.into_iter().chain(groove));
        bodies.push(solid);
        bodies.extend(scene_adjoining::solid(
            joint,
            index,
            canvas::body_tint(index),
        ));
    }
    let mut bolts = Vec::new();
    let mut marks = Vec::new();
    for item in &joint.bolts() {
        let (solids, mark) = bolt(joint, item, stack);
        bolts.extend(solids);
        marks.push(mark);
    }
    let patches = bodies.iter().chain(&bolts).flat_map(|solid| &solid.patches);
    let corners = patches.flat_map(|patch| patch.points.iter().copied());
    let load_points = joint.loads.iter().map(|load| load.point);
    let model: Vec<[f64; 3]> = corners.chain(load_points).collect();
    let mark_unit = enclosing(model.iter().copied())?.1.max(SMALLEST_UNIT);
    // The sphere also holds the marks: the arrows and arcs of the loads and
    // the arrows that the loads of the bolts get above the heads.
    let reach = bolt_marks::ARROW_SHARE * mark_unit;
    let above = marks.iter().map(|mark| {
        let [x, y, z] = mark.top;
        [x, y + reach, z]
    });
    let load_marks = load_marks::Scale::of(joint, mark_unit).extent(joint);
    let reached = load_marks.into_iter().chain(above);
    let (center, radius) = enclosing(model.iter().copied().chain(reached))?;
    Some(Scene {
        bodies,
        bolts,
        marks,
        center,
        radius,
        mark_unit,
    })
}
