// BoltJointCheck - crates/bjc-fem/src/frame_room.rs
// Room around the counterbores, bearing rings and holes of the bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fastener::Fastener;
use bjc_core::geometry::edge_distance;
use bjc_core::model::{Body, Bolt, Joint};

use std::f64::consts::PI;

use crate::frame::Frame;
use crate::outline::{distance, Point};

/// Share of the room around a counterbore by which the mesh may widen it.
pub const SINK_GROWTH: f64 = 0.1;

/// Fewest corners of the polygon of a round outline or bore.
pub const ROUND_SEGMENTS: usize = 16;
/// Share of the wall between a hole and a round outline or bore by which
/// the polygon of that circle may leave the circle.
pub const ROUND_SHARE: f64 = 0.25;

/// Fewest corners of the circle `radius` around `center`, at least `least`,
/// so that its polygon keeps the walls between the circle and the holes:
/// the corners of a polygon with the area of the circle lie about
/// radius * pi^2 / (3 n^2) outside it, its edges cut it by half that. A
/// wall wider than the hole diameter needs no more corners than `least`.
pub fn round_least(joint: &Joint, center: Point, radius: f64, least: usize) -> usize {
    let mut needed = least;
    for bolt in joint.bolts() {
        let Some(kind) = joint.fasteners.get(bolt.fastener) else {
            continue;
        };
        let hole = kind.hole_diameter / 2.0;
        let apart = distance(center, [bolt.x, bolt.z]);
        let wall = (radius - apart).abs() - hole;
        if wall.is_nan() || wall <= 0.0 || wall >= 2.0 * hole {
            continue;
        }
        let corners = PI * (radius / (3.0 * ROUND_SHARE * wall)).sqrt();
        needed = needed.max(corners.ceil() as usize);
    }
    needed
}

/// Smallest distance of the counterbore of the bolt from the edge of the
/// uppermost body and from the holes and counterbores of the other bolts.
pub fn sink_room(joint: &Joint, bolts: &[Bolt], index: usize) -> f64 {
    let opening = |bolt: &Bolt| {
        let kind = joint.fasteners.get(bolt.fastener);
        let wide = |kind: &Fastener| {
            let sink = kind.counterbore.map_or(0.0, |sink| sink.diameter);
            sink.max(kind.hole_diameter) / 2.0
        };
        kind.map_or(0.0, wide)
    };
    let own = &bolts[index];
    let radius = opening(own);
    let to_edge = |last: &Body| edge_distance(last, own.x, own.z) - radius;
    let mut room = joint.bodies.last().map_or(f64::MAX, to_edge);
    for (other, bolt) in bolts.iter().enumerate() {
        if other != index {
            let apart = (bolt.x - own.x).hypot(bolt.z - own.z);
            room = room.min(apart - radius - opening(bolt));
        }
    }
    room
}

/// Marks the bearing rings that an edge of their body or another bolt cuts.
/// A head in a counterbore bears on its floor and meets nothing there.
pub fn clearances(frame: &mut Frame, joint: &Joint) {
    let (Some(first), Some(last)) = (joint.bodies.first(), joint.bodies.last()) else {
        return;
    };
    let spans: Vec<[f64; 2]> = frame
        .bolts
        .iter()
        .map(|rings| {
            let sink = rings.counterbore.as_ref().map(|sink| sink.0.reach);
            [sink.unwrap_or(rings.head.reach), rings.nut_ring().reach]
        })
        .collect();
    for index in 0..frame.bolts.len() {
        let center = frame.bolts[index].hole.center;
        let others = |side: usize, reach: f64| {
            (0..spans.len())
                .filter(|other| *other != index)
                .all(|other| {
                    let apart = distance(center, frame.bolts[other].hole.center);
                    apart >= reach + spans[other][side]
                })
        };
        let rings = &frame.bolts[index];
        let sunk = rings.counterbore.is_some();
        let head = rings.head.reach;
        let nut = rings.nut_ring().reach;
        let on_last = edge_distance(last, center[0], center[1]) >= head;
        let on_first = edge_distance(first, center[0], center[1]) >= nut;
        let head_whole = sunk || (on_last && others(0, head));
        let nut_whole = on_first && others(1, nut);
        frame.bolts[index].head_whole = head_whole;
        frame.bolts[index].nut_whole = nut_whole;
    }
}
