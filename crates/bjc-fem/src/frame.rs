// BoltJointCheck - crates/bjc-fem/src/frame.rs
// Constraint loops of the stack: body outlines and the circles of every bolt.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::Counterbore;
use bjc_core::countersunk::Cone;
use bjc_core::model::{Joint, ShapeKind};

use crate::finding::Finding;
use crate::frame_adjoining::{adjoining_loops, AdjoiningLoops};
use crate::frame_room::{clearances, round_least, sink_room, ROUND_SEGMENTS, SINK_GROWTH};
use crate::frame_weld::{join_loops, OUTLINE_REACH};
use crate::outline::{contains, distance, rectangle, segments, Point, Ring};
use crate::settings::MeshSettings;

/// Outline of one body in the plan and the bolts that pass through it.
#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub outer: Vec<Point>,
    pub bore: Option<Ring>,
    /// Indices of the bolts whose axis lies in the body.
    pub bolts: Vec<usize>,
    /// Structure on the outer face of the body.
    pub adjoining: Option<AdjoiningLoops>,
}

impl Region {
    pub fn contains(&self, point: Point) -> bool {
        let bored = self.bore.as_ref().is_some_and(|bore| bore.contains(point));
        contains(&self.outer, point) && !bored
    }
}

/// Circles of one bolt. All of them share centre and segment count, so their
/// corners lie on common rays.
#[derive(Debug, Clone, PartialEq)]
pub struct BoltRings {
    pub hole: Ring,
    /// Bearing diameter under the head.
    pub head: Ring,
    /// Bearing diameter of the nut where it differs from the head.
    pub nut: Option<Ring>,
    /// Counterbore of the last body with its depth.
    pub counterbore: Option<(Ring, f64)>,
    /// Cone of the countersink of a countersunk head. The plan keeps the
    /// hole; the mesh is fitted to the cone afterwards (see `cone`), and
    /// the ring under the head bounds the zone it reshapes.
    pub cone: Option<Cone>,
    /// Chamfer d_ha at the hole under head and nut, where it leaves strips
    /// for triangles to the hole and to the bearing rings; the bearings
    /// start there (see `chamfers`).
    pub chamfer: Option<Ring>,
    /// Whether the whole ring under the head bears: it lies on its body,
    /// meets no other bolt and no loop bends its edge.
    pub head_whole: bool,
    /// The same for the ring of the nut under the first body.
    pub nut_whole: bool,
}

impl BoltRings {
    pub fn nut_ring(&self) -> &Ring {
        self.nut.as_ref().unwrap_or(&self.head)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub regions: Vec<Region>,
    pub bolts: Vec<BoltRings>,
    /// Largest distance by which an outline, a bore, a hole or a counterbore
    /// was moved onto a loop it ran close to or away from it.
    pub welded: f64,
    /// Smallest reach of a loop that was moved; none without such a loop.
    pub finest: Option<f64>,
}

/// Smallest distance of two circles of one bolt as a share of the width of
/// its narrower bearing ring.
pub const RING_GAP: f64 = 0.5;
/// Smallest strip between head and counterbore as that share.
pub const RING_SLIM: f64 = 0.2;

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

fn region(joint: &Joint, index: usize, size: f64) -> Result<Region, Finding> {
    let body = &joint.bodies[index];
    let center = [body.x, body.z];
    let placed = body.x.is_finite() && body.z.is_finite();
    if !placed || !positive(body.size_a) || !positive(body.thickness) {
        return Err(Finding::BodySize { body: index });
    }
    let round = |diameter: f64| {
        let radius = diameter / 2.0;
        let least = round_least(joint, center, radius, ROUND_SEGMENTS);
        Ring::new(center, radius, segments(radius, size, least))
    };
    let (outer, bore) = match body.shape {
        ShapeKind::Rectangle if positive(body.size_b) => (
            rectangle(center, [body.size_a / 2.0, body.size_b / 2.0]),
            None,
        ),
        ShapeKind::Disc => (round(body.size_a).points, None),
        ShapeKind::Ring if positive(body.size_b) && body.size_b < body.size_a => {
            (round(body.size_a).points, Some(round(body.size_b)))
        }
        _ => return Err(Finding::BodySize { body: index }),
    };
    Ok(Region {
        outer,
        bore,
        bolts: Vec::new(),
        adjoining: None,
    })
}

/// Builds the loops of all bodies and bolts. Sizes that cannot form a body or
/// a hole end with a finding.
pub fn frame(joint: &Joint, settings: &MeshSettings) -> Result<Frame, Finding> {
    let reach = OUTLINE_REACH * settings.size;
    frame_within(joint, settings, [reach, reach], false)
}

/// The frame whose outlines and bearing rings join nearby loops where they
/// come closer than the two distances of `reach`. With `free` every face
/// of a body has a triangulation of its own, and the nut keeps its circle
/// however close it comes to that of the head or of the counterbore.
pub fn frame_within(
    joint: &Joint,
    settings: &MeshSettings,
    reach: [f64; 2],
    free: bool,
) -> Result<Frame, Finding> {
    if joint.bodies.is_empty() {
        return Err(Finding::NoBodies);
    }
    let mut regions = Vec::new();
    for index in 0..joint.bodies.len() {
        let mut region = region(joint, index, settings.size)?;
        region.adjoining = adjoining_loops(joint, index, settings.size)?;
        regions.push(region);
    }
    let mut bolts = Vec::new();
    let placed = joint.bolts();
    for (index, bolt) in placed.iter().enumerate() {
        let wrong = Finding::BoltSize { bolt: index };
        let kind = joint.fasteners.get(bolt.fastener).ok_or(wrong.clone())?;
        let center = [bolt.x, bolt.z];
        let hole = kind.hole_diameter / 2.0;
        let cone = kind.cone();
        let head = cone.map_or(kind.head_diameter / 2.0, |cone| cone.zone());
        let nut = kind.nut.bearing_diameter / 2.0;
        let finite = bolt.x.is_finite() && bolt.z.is_finite();
        if !finite || !positive(hole) || !head.is_finite() || head <= hole {
            return Err(wrong);
        }
        let plain = cone.is_none() && kind.counterbore.is_none_or(|bore| !positive(bore.depth));
        let bearing = if joint.assembly.has_nut() && nut > hole {
            head.min(nut)
        } else {
            head
        };
        let chamfer = kind
            .chamfer
            .map(|diameter| diameter / 2.0)
            .filter(|_| plain);
        let least = chamfer.map_or(0, |radius| crate::chamfers::sides(hole, radius, bearing));
        let count = segments(hole, settings.size, settings.hole_segments.max(least));
        let edge = 2.0 * std::f64::consts::PI * hole / count as f64;
        let ring = |radius: f64| Ring::new(center, radius, count);
        let with_nut = joint.assembly.has_nut() && nut > hole;
        // Two circles of a bolt closer than this share one polygon: the
        // strip between them would need triangles far smaller than the rings.
        let narrow = if with_nut { head.min(nut) } else { head } - hole;
        let gap = (edge / 4.0).max(RING_GAP * narrow);
        let strip = if free { 0.0 } else { gap };
        let apart = with_nut && (nut - head).abs() > strip;
        // A counterbore close to the head is widened to leave a strip for
        // triangles, as far as the room around it allows.
        let widened = |bore: Counterbore| {
            let given = bore.diameter / 2.0;
            let wanted = (head + gap - given).max(0.0);
            let room = sink_room(joint, &placed, index).max(0.0);
            (ring(given + wanted.min(SINK_GROWTH * room)), bore.depth)
        };
        let sunk = kind
            .counterbore
            .filter(|bore| positive(bore.depth) && cone.is_none());
        let counterbore = sunk.map(widened);
        // Where no strip is left, the head bears on the whole floor.
        let slim = |sink: &(Ring, f64)| sink.0.radius - head < RING_SLIM * narrow;
        let floor = counterbore.as_ref().filter(|sink| slim(sink));
        let head_ring = floor.map_or_else(|| ring(head), |sink| sink.0.clone());
        let head_whole = floor.is_none();
        // A bore that is the hole of a bolt on its axis is that hole: the
        // bolt passes through the body and its rings shape the mesh there.
        let is_hole = |bore: &Ring| {
            distance(bore.center, center) <= edge / 4.0 && bore.radius <= hole + edge / 4.0
        };
        for region in regions.iter_mut() {
            if region.bore.as_ref().is_some_and(is_hole) {
                region.bore = None;
            }
        }
        for region in regions.iter_mut().filter(|region| region.contains(center)) {
            region.bolts.push(index);
        }
        // A nut ring of nearly the size of the counterbore uses its circle.
        let like_sink = |sink: &(Ring, f64)| (sink.0.radius - nut).abs() <= strip;
        let nut_ring = match counterbore.as_ref().filter(|sink| like_sink(sink)) {
            Some(sink) if apart => Some(sink.0.clone()),
            _ => apart.then(|| ring(nut)),
        };
        let bearing = if apart { head.min(nut) } else { head };
        let fits = |radius: &f64| radius - hole >= edge / 4.0 && bearing - radius >= edge / 4.0;
        let plain = plain && counterbore.is_none();
        let chamfer = chamfer.filter(|radius| plain && fits(radius)).map(ring);
        bolts.push(BoltRings {
            hole: ring(hole),
            head: head_ring,
            nut: nut_ring,
            counterbore,
            cone,
            chamfer,
            head_whole,
            nut_whole: true,
        });
    }
    // Every bolt passes through every body. A body that misses one would
    // join the rings of that bolt to its outline.
    for (body, region) in regions.iter().enumerate() {
        let bore = usize::from(region.bore.is_some());
        if region.bolts.len() < placed.len() {
            return Err(Finding::HoleCount {
                body,
                expected: placed.len() + bore,
                found: region.bolts.len() + bore,
            });
        }
    }
    let mut frame = Frame {
        regions,
        bolts,
        welded: 0.0,
        finest: None,
    };
    clearances(&mut frame, joint);
    join_loops(&mut frame, reach)?;
    Ok(frame)
}
