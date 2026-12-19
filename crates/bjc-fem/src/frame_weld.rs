// BoltJointCheck - crates/bjc-fem/src/frame_weld.rs
// Joins the loops of a frame where they run close to each other.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Order and tolerances of the joining. Hole walls come first and stay as
//! they are. Outlines and bores follow in the order of the bodies, then
//! the counterbores, then the edges of the bearing rings, which bound no
//! material and give way to every other loop. The outer and the inner loop
//! of a hollow structure form one family: the inner loop never follows the
//! outer one, so a wall thinner than the reach keeps its width and its
//! material instead of closing to a line.

use crate::finding::Finding;
use crate::frame::Frame;
use crate::outline::{distance, Point, Ring};
use crate::weld::{weld, Class, Loop};

/// Reach of an outline as a share of the edge length of the mesh.
pub const OUTLINE_REACH: f64 = 0.1;
/// Upper bound of the reach of an outline as a share of the smallest hole
/// diameter: no hole fits between two outlines that are joined.
pub const HOLE_SHARE: f64 = 0.5;
/// Reach of the circles of a bolt as a share of the width of its narrower
/// bearing ring.
pub const RING_REACH: f64 = 0.5;
/// Smallest wall the mesh leaves beside a hole, as a share of its diameter.
/// A thinner wall of the input is meshed with this width.
pub const WALL_KEEP: f64 = 0.05;
/// A loop moved by less than this share of its reach counts as unmoved.
const UNMOVED: f64 = 1e-9;

#[derive(Debug, Clone, Copy)]
enum Slot {
    Hole(usize),
    Outer(usize),
    Bore(usize),
    /// Outer loop of the structure of the body.
    Adjoin(usize),
    /// Inner loop of a hollow structure.
    AdjoinInner(usize),
    Sink(usize),
    Head(usize),
    Nut(usize),
}

/// The loop of the slot. `top` is the number of the uppermost body: a
/// counterbore lies inside its outline and outside its bore. The circles
/// of a bolt share the number of the bolt as family, the loops of a
/// structure the number of its body after those of all `bolts`.
fn entry(slot: Slot, points: &[Point], class: Class, reach: f64, [top, bolts]: [usize; 2]) -> Loop {
    let family = match slot {
        Slot::Hole(bolt) | Slot::Sink(bolt) | Slot::Head(bolt) | Slot::Nut(bolt) => Some(bolt),
        Slot::Adjoin(body) | Slot::AdjoinInner(body) => Some(bolts + body),
        Slot::Outer(_) | Slot::Bore(_) => None,
    };
    let solid = match slot {
        Slot::Hole(_) | Slot::Sink(_) => Some(false),
        Slot::Outer(body) if body == top => Some(true),
        Slot::Bore(body) if body == top => Some(false),
        _ => None,
    };
    Loop {
        points: points.to_vec(),
        class,
        family,
        reach,
        solid,
        moved: 0.0,
    }
}

/// Takes the joined corners into the ring; its reach grows with them.
fn renew(ring: &mut Ring, points: Vec<Point>) {
    let furthest = |reach: f64, point: &Point| reach.max(distance(ring.center, *point));
    ring.reach = points.iter().fold(ring.reach, furthest);
    ring.points = points;
}

/// Joins the loops of the frame. `reach` holds the distances below which an
/// outline and a bearing ring join a nearby loop.
pub fn join_loops(frame: &mut Frame, [reach, ring_reach]: [f64; 2]) -> Result<(), Finding> {
    let smallest = frame
        .bolts
        .iter()
        .map(|bolt| 2.0 * bolt.hole.radius)
        .fold(f64::MAX, f64::min);
    let outline = reach.min(HOLE_SHARE * smallest);
    let mut slots = Vec::new();
    let mut loops = Vec::new();
    let top = frame.regions.len().saturating_sub(1);
    let counts = [top, frame.bolts.len()];
    let mut add = |slot: Slot, points: &[Point], class: Class, reach: f64| {
        slots.push(slot);
        loops.push(entry(slot, points, class, reach, counts));
    };
    for (bolt, rings) in frame.bolts.iter().enumerate() {
        let wall = WALL_KEEP * 2.0 * rings.hole.radius;
        add(Slot::Hole(bolt), &rings.hole.points, Class::Hole, wall);
    }
    for (body, region) in frame.regions.iter().enumerate() {
        add(Slot::Outer(body), &region.outer, Class::Outline, outline);
        if let Some(bore) = &region.bore {
            add(Slot::Bore(body), &bore.points, Class::Outline, outline);
        }
        if let Some(part) = &region.adjoining {
            add(Slot::Adjoin(body), &part.outer, Class::Outline, outline);
            if let Some(inner) = &part.inner {
                add(Slot::AdjoinInner(body), inner, Class::Outline, outline);
            }
        }
    }
    let reach = |bolt: usize| {
        let rings = &frame.bolts[bolt];
        let narrow = rings.head.radius.min(rings.nut_ring().radius) - rings.hole.radius;
        ring_reach.min(RING_REACH * narrow)
    };
    for (bolt, rings) in frame.bolts.iter().enumerate() {
        if let Some((sink, _)) = &rings.counterbore {
            add(Slot::Sink(bolt), &sink.points, Class::Sink, reach(bolt));
        }
    }
    for (bolt, rings) in frame.bolts.iter().enumerate() {
        add(
            Slot::Head(bolt),
            &rings.head.points,
            Class::Ring,
            reach(bolt),
        );
        if let Some(nut) = &rings.nut {
            add(Slot::Nut(bolt), &nut.points, Class::Ring, reach(bolt));
        }
    }
    weld(&mut loops)?;
    for (slot, joined) in slots.into_iter().zip(loops) {
        let unmoved = joined.moved <= UNMOVED * joined.reach;
        if !unmoved {
            frame.finest = Some(
                frame
                    .finest
                    .map_or(joined.reach, |finest| finest.min(joined.reach)),
            );
        }
        match slot {
            Slot::Hole(bolt) => {
                renew(&mut frame.bolts[bolt].hole, joined.points);
                // A moved hole leaves no room for the ring of a chamfer.
                if !unmoved {
                    frame.bolts[bolt].chamfer = None;
                }
                frame.welded = frame.welded.max(joined.moved);
            }
            Slot::Outer(body) => {
                frame.regions[body].outer = joined.points;
                frame.welded = frame.welded.max(joined.moved);
            }
            Slot::Bore(body) => {
                if let Some(bore) = frame.regions[body].bore.as_mut() {
                    renew(bore, joined.points);
                }
                frame.welded = frame.welded.max(joined.moved);
            }
            Slot::Adjoin(body) | Slot::AdjoinInner(body) => {
                if let Some(part) = frame.regions[body].adjoining.as_mut() {
                    match slot {
                        Slot::Adjoin(_) => part.outer = joined.points,
                        _ => part.inner = Some(joined.points),
                    }
                }
                frame.welded = frame.welded.max(joined.moved);
            }
            Slot::Sink(bolt) => {
                if let Some((sink, _)) = frame.bolts[bolt].counterbore.as_mut() {
                    renew(sink, joined.points);
                }
                frame.welded = frame.welded.max(joined.moved);
            }
            Slot::Head(bolt) => {
                let rings = &mut frame.bolts[bolt];
                renew(&mut rings.head, joined.points);
                rings.head_whole &= unmoved;
                if !unmoved {
                    rings.chamfer = None;
                }
                // Without a ring of its own the nut bears on the head ring.
                if rings.nut.is_none() {
                    rings.nut_whole &= unmoved;
                }
            }
            Slot::Nut(bolt) => {
                let rings = &mut frame.bolts[bolt];
                if let Some(nut) = rings.nut.as_mut() {
                    renew(nut, joined.points);
                }
                rings.nut_whole &= unmoved;
                if !unmoved {
                    rings.chamfer = None;
                }
            }
        }
    }
    Ok(())
}
