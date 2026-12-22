// BoltJointCheck - crates/bjc-fem/src/solid_bolts.rs
// Solid bolts in the model: their meshes and the nodes that touch the plates.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every solid bolt is meshed on its own (see `solid_mesh`) and appended
//! to the mesh of the plates. Its head bearing face, the bearing face of
//! its nut and the surface of its engaged thread are tied to the bearing
//! rings and the wall of the tapped hole (see `solid_tie`); the clearance
//! hole has no contact with the shank. The two reference points of the
//! bolt stay distributing couplings of the plate rings: they carry no load
//! and measure the motion of the plates. Materials, cut couplings and
//! ties follow in `solid_couple`.
//!
//! The engaged thread is tied to its bore or merged into its nut, so the
//! model lacks the resilience of the thread turns. Blatt 2, 7.3.1.3, takes
//! that part from Blatt 1: a third coupling measures the core where the
//! clamp length starts, and `solid_cut` adds what the model lacks against
//! delta_G + delta_M of Blatt 1.
//!
//! The first spoke of every bolt points away from the middle of all bolts,
//! so bolts that lie symmetric to each other in the joint carry the same
//! mirror symmetric mesh in their own radial frame (see `solid_mesh`). A
//! bolt in that middle keeps the first spoke along x.

use std::ops::Range;

use bjc_core::calc::single::point::point;
use bjc_core::data::thread::lookup;
use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;

use crate::finding::Finding;
use crate::mesh::Mesh;
use crate::solid_cone::HeadCone;
use crate::solid_mesh::solid_mesh;
use crate::solid_shape::{shape, Seat};

/// Stiffness of a locking spring of the cut over modulus times diameter.
const LOCK: f64 = 1e3;
/// Distance over d within which a bolt node finds the plate face it is tied to.
const REACH: f64 = 0.3;

/// A solid bolt in the model, with global node and element numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct SolidPart {
    pub nodes: Range<usize>,
    pub elements: Range<usize>,
    /// Layer of every element of the bolt, in order.
    pub layers: Vec<usize>,
    pub levels: Vec<f64>,
    pub axis: [f64; 2],
    /// Node pairs of the cut, below and above.
    pub cut: Vec<[usize; 2]>,
    /// Stiffness of a locking spring in N/mm.
    pub lock: f64,
    /// Distributing couplings of the lower and the upper cut face.
    pub couplings: [usize; 2],
    /// Sum of the squared distances of the lower cut nodes from the axis.
    pub spread: f64,
    /// Levels of the start of the clamp length, the low section, the cut
    /// in the middle, the high section and the head bearing.
    pub marks: [usize; 5],
    /// Nodes on the head bearing face, the nut bearing face and the engaged thread.
    pub head: Vec<usize>,
    pub nut: Vec<usize>,
    pub engaged: Vec<usize>,
    /// Nodes of the core in the plane where the clamp length starts.
    pub core: Vec<usize>,
    /// Distributing coupling of the core nodes; it carries no load.
    pub probe: usize,
    /// Resilience delta_G + delta_M of the engaged thread and the nut or
    /// tapped region after Blatt 1, Eq. (20) to (27), in mm/N.
    pub engaged_resilience: f64,
    pub modulus: f64,
    pub reach: f64,
}

fn heights(mesh: &Mesh, nodes: &[usize]) -> Option<[f64; 2]> {
    let height = |node: &usize| mesh.nodes[*node][1];
    let low = nodes.iter().map(height).reduce(f64::min)?;
    let high = nodes.iter().map(height).reduce(f64::max)?;
    Some([low, high])
}

/// Angle of the direction from the middle of all bolts to the bolt; zero
/// for a bolt within `near` of that middle.
fn turn(middle: [f64; 2], axis: [f64; 2], near: f64) -> f64 {
    let away = [axis[0] - middle[0], axis[1] - middle[1]];
    if away[0].hypot(away[1]) <= near {
        return 0.0;
    }
    away[1].atan2(away[0])
}

/// Meshes the solid bolts and appends them to the mesh.
pub fn append(joint: &Joint, mesh: &mut Mesh) -> Result<Vec<SolidPart>, Finding> {
    let mut parts = Vec::new();
    let placed = joint.bolts();
    let count = placed.len().max(1) as f64;
    let middle = [
        placed.iter().map(|bolt| bolt.x).sum::<f64>() / count,
        placed.iter().map(|bolt| bolt.z).sum::<f64>() / count,
    ];
    for (bolt, place) in placed.iter().enumerate() {
        let missing = Finding::BoltSets { bolt };
        let fastener = &joint.fasteners[place.fastener];
        let thread = lookup(fastener.diameter, fastener.pitch).ok_or(Finding::Fastener {
            fastener: place.fastener,
        })?;
        let sets = mesh.bolts.get(bolt).ok_or(missing.clone())?;
        let [low, high] = heights(mesh, &sets.head).ok_or(missing.clone())?;
        let cone = match fastener.cone() {
            Some(cone) => {
                let top = stack_layers(joint).last().map(|span| span[1]);
                let top = top.ok_or(missing.clone())?;
                Some(HeadCone {
                    cone,
                    top,
                    shank: fastener.shank_diameter() / 2.0,
                })
            }
            None => None,
        };
        if cone.is_none() && high - low > 1e-6 * thread.d {
            return Err(Finding::SolidHead { bolt });
        }
        let nut = heights(mesh, &sets.nut).map(|[low, _]| low);
        let engaged = if nut.is_none() {
            Some(heights(mesh, &sets.thread).ok_or(missing.clone())?)
        } else {
            None
        };
        let axis = [place.x, place.z];
        let seat = Seat {
            axis,
            turn: turn(middle, axis, 1e-6 * thread.d),
            head: cone.map_or((low + high) / 2.0, |cone| cone.seat()),
            nut,
            engaged,
            cone,
        };
        let outline = shape(fastener, &thread, &joint.fem.solid, joint.fem.mesh, seat)?;
        let local = solid_mesh(&outline);
        let offset = mesh.nodes.len();
        let start = mesh.elements.len();
        mesh.nodes.extend(&local.nodes);
        let shifted = |element: &[usize; 10]| element.map(|node| node + offset);
        mesh.elements.extend(local.elements.iter().map(shifted));
        mesh.report.nodes += local.nodes.len();
        mesh.report.elements += local.elements.len();
        let tolerance = 1e-6 * thread.d;
        let radius = |node: &[f64; 3]| (node[0] - place.x).hypot(node[2] - place.z);
        let select = |test: &dyn Fn(&[f64; 3]) -> bool| -> Vec<usize> {
            let found = local
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, node)| test(node));
            found.map(|(index, _)| index + offset).collect()
        };
        let outside = |node: &[f64; 3]| radius(node) >= outline.hole - tolerance;
        let at = |height: f64, node: &[f64; 3]| (node[1] - height).abs() <= tolerance;
        let head = match cone {
            Some(cone) => select(&|node| cone.bears(radius(node), node[1])),
            None => select(&|node| at(seat.head, node) && outside(node)),
        };
        let nut_nodes = nut.map_or(Vec::new(), |plane| {
            select(&|node| at(plane, node) && outside(node))
        });
        let engaged_nodes = engaged.map_or(Vec::new(), |[low, high]| {
            let within =
                |node: &[f64; 3]| node[1] >= low - tolerance && node[1] <= high + tolerance;
            select(&|node| within(node) && radius(node) >= outline.thread - tolerance)
        });
        let base = outline.levels[outline.base];
        let core = select(&|node| at(base, node) && radius(node) <= outline.thread + tolerance);
        let pieces = point(joint, place.fastener)
            .map_err(|_| Finding::Fastener {
                fastener: place.fastener,
            })?
            .resilience
            .pieces;
        parts.push(SolidPart {
            nodes: offset..mesh.nodes.len(),
            elements: start..mesh.elements.len(),
            layers: local.layers,
            levels: outline.levels.clone(),
            axis: outline.axis,
            cut: local
                .cut
                .iter()
                .map(|pair| pair.map(|node| node + offset))
                .collect(),
            lock: LOCK * fastener.modulus_bolt * thread.d,
            couplings: [0, 0],
            spread: 0.0,
            marks: [
                outline.base,
                outline.low,
                outline.cut,
                outline.high,
                outline.head,
            ],
            head,
            nut: nut_nodes,
            engaged: engaged_nodes,
            core,
            probe: 0,
            engaged_resilience: pieces.engaged.resilience() + pieces.nut.resilience(),
            modulus: fastener.modulus_bolt,
            reach: REACH * thread.d,
        });
    }
    Ok(parts)
}
