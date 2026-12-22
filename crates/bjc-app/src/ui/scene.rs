// BoltJointCheck - crates/bjc-app/src/ui/scene.rs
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

use bjc_core::assembly::HeadKind;
use bjc_core::data::{fastener::head_height, heads, parts};
use bjc_core::fastener::Fastener;
use bjc_core::fittings::Washer;
use bjc_core::geometry::{body_bounds, stack_layers};
use bjc_core::model::{Body, Bolt, Joint, ShapeKind};

use super::scene_bounds::{enclosing, Extent};
use super::scene_fittings::{fitting, washer};
use super::solid::{cuboid, pillar, tube, Pillar, Solid, Tint};
use super::{
    bolt_marks, canvas, load_marks, scene_adjoining, scene_bores, scene_groove, scene_head,
};

pub(super) const ROUND_SIDES: usize = 40;
const SHANK_SIDES: usize = 14;
/// Heights of head and nut in bolt diameters for a size that the product
/// standards do not list.
const HEAD_HEIGHT: f64 = 0.65;
const NUT_HEIGHT: f64 = 0.8;
pub(super) const BOLT_TINT: Tint = [176, 184, 196, 255];
/// Smallest mark unit in mm, for a joint that is a single point.
const SMALLEST_UNIT: f64 = 10.0;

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
    /// Index of the bolt of every part in `bolts`.
    pub owners: Vec<usize>,
    pub marks: Vec<BoltMark>,
    /// Centre and radius of a sphere that holds everything drawn.
    pub center: [f64; 3],
    pub radius: f64,
    /// Cylinder about the same points, which the view fits to its surface.
    pub extent: Extent,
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
    // The shank ends where its length ends: in a tapped joint it shows how
    // far the bolt reaches into the thread of the lowest body.
    let shank_low = length_start - fastener.bolt_length;
    // Washers under the head hide the shank as the head does.
    let shank_high = seat.min(head_low);
    let shank = |low: f64, high: f64| {
        let shape = Pillar {
            x: bolt.x,
            z: bolt.z,
            radius: bolt.diameter / 2.0,
            low,
            high,
            sides: SHANK_SIDES,
        };
        pillar(shape, BOLT_TINT)
    };
    let mut solids = vec![head];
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
        // The view sorts whole solids by their centre. A shank drawn through
        // nut and washer would have its centre in the stack, count as nearer
        // than the nut seen from above and cover it; so the shank is drawn
        // in the stack and below the nut only.
        solids.push(shank(shank_low.max(stack[0]), shank_high));
        if shank_low < nut_low {
            solids.push(shank(shank_low, nut_low));
        }
    } else {
        solids.push(shank(shank_low, shank_high));
    }
    let mark = BoltMark {
        top: [bolt.x, head_top, bolt.z],
        name: bolt.name.clone(),
    };
    (solids, mark)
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
    let mut owners = Vec::new();
    let mut marks = Vec::new();
    for (index, item) in joint.bolts().iter().enumerate() {
        let (solids, mark) = bolt(joint, item, stack);
        owners.extend(std::iter::repeat_n(index, solids.len()));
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
    let drawn: Vec<[f64; 3]> = model.into_iter().chain(load_marks).chain(above).collect();
    let (center, radius) = enclosing(drawn.iter().copied())?;
    let extent = Extent::about(center, drawn.into_iter());
    Some(Scene {
        bodies,
        bolts,
        owners,
        marks,
        center,
        radius,
        extent,
        mark_unit,
    })
}
