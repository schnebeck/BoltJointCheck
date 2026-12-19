// BoltJointCheck - crates/bjc-fem/src/tet/web.rs
// Thin webs between the openings and the outlines of the frame.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A hole or a counterbore that comes closer to an outline than a share of
//! the edge length there leaves a web of material thinner than the
//! elements. The corners of the opening that come that close form runs
//! along the opening, one run for each outline the opening faces. A run,
//! with the feet of its corners on the outline, closes the contour of the
//! web's patch in the plan: the arc of the opening, the lines from its ends
//! square to the outline (radial at a round outline) and the piece of the
//! outline between them. Within the patch and the height of its body the
//! size field asks for an edge length of half the narrowest width, but at
//! least a share of the hole diameter; away from the patch the edge length
//! grows with the distance in the plan and beyond the faces of the body
//! (see `Web::wish`). The walls on both sides of the web and the faces
//! across it get triangles narrower than the web, the rest of the body
//! and an adjoining structure that rises from it do not. The openings of
//! another bolt in the same body count as outlines: two holes that close
//! leave a web between them as well.

use crate::frame::{Frame, Region};
use crate::outline::{distance, Point};
use crate::tet::field::Field;

/// Share of the edge length the field asks below which a gap is a web.
const THIN: f64 = 0.2;
/// Smallest edge length at a web as share of the diameter of its hole: a
/// web of nearly no width never asks for more elements than this.
const LEAST: f64 = 0.1;
/// The same for a web between the holes of two bolts. Between two round
/// walls the web is thin over a short length only, where the elements
/// have to be narrower than across a web beside an outline.
const LEAST_BETWEEN: f64 = 0.05;
/// Edge length at a web as share of its width.
const ACROSS: f64 = 0.5;

/// A thin web: the contour of its patch in the plan, lowest and highest y
/// of its body and the edge length within.
#[derive(Debug, Clone, PartialEq)]
pub struct Web {
    pub contour: Vec<Point>,
    pub height: [f64; 2],
    pub size: f64,
}

impl Web {
    /// Edge length the web wishes at the point [x, y, z]: its own within
    /// the patch and the height of the body, growing by `growth` per length
    /// away from the patch and beyond the faces of the body.
    pub fn wish(&self, growth: f64, point: [f64; 3]) -> f64 {
        let plan = [point[0], point[2]];
        let across = if inside(plan, &self.contour) {
            0.0
        } else {
            nearest(plan, &self.contour).1
        };
        let along = (self.height[0] - point[1])
            .max(point[1] - self.height[1])
            .max(0.0);
        self.size + growth * across.hypot(along)
    }
}

/// Whether the point lies within the closed loop, by the crossings of a
/// line from it in the direction of x.
fn inside(point: Point, points: &[Point]) -> bool {
    let mut within = false;
    for at in 0..points.len() {
        let [from, to] = [points[at], points[(at + 1) % points.len()]];
        if (from[1] > point[1]) != (to[1] > point[1]) {
            let share = (point[1] - from[1]) / (to[1] - from[1]);
            if point[0] < from[0] + share * (to[0] - from[0]) {
                within = !within;
            }
        }
    }
    within
}

/// Nearest point of the closed loop to the point and its distance.
fn nearest(point: Point, points: &[Point]) -> (Point, f64) {
    let mut best = (point, f64::MAX);
    for at in 0..points.len() {
        let [from, to] = [points[at], points[(at + 1) % points.len()]];
        let axis = [to[0] - from[0], to[1] - from[1]];
        let length = axis[0] * axis[0] + axis[1] * axis[1];
        let offset = [point[0] - from[0], point[1] - from[1]];
        let share = if length > 0.0 {
            ((offset[0] * axis[0] + offset[1] * axis[1]) / length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let foot = [from[0] + share * axis[0], from[1] + share * axis[1]];
        let gap = distance(point, foot);
        if gap < best.1 {
            best = (foot, gap);
        }
    }
    best
}

/// The patch of one run of corners of the opening: the corners, then the
/// feet of their gaps on the outline in reverse order.
fn patch(opening: &[Point], run: &[(usize, Point, f64)], height: [f64; 2], least: f64) -> Web {
    let mut contour: Vec<Point> = run.iter().map(|item| opening[item.0]).collect();
    contour.extend(run.iter().rev().map(|item| item.1));
    let narrowest = run.iter().map(|item| item.2).fold(f64::MAX, f64::min);
    Web {
        contour,
        height,
        size: (ACROSS * narrowest).max(least),
    }
}

/// Patches of the webs between an opening and an outline: the corners of
/// the opening whose gap to the outline is below `THIN` times the edge
/// length the field asks in its middle, in runs of neighbours along the
/// opening.
fn patches(
    field: &Field,
    [opening, outline]: [&[Point]; 2],
    height: [f64; 2],
    least: f64,
    webs: &mut Vec<Web>,
) {
    let count = opening.len();
    let near: Vec<Option<(Point, f64)>> = opening
        .iter()
        .map(|corner| {
            let (foot, gap) = nearest(*corner, outline);
            let middle = [(corner[0] + foot[0]) / 2.0, (corner[1] + foot[1]) / 2.0];
            (gap < THIN * field.size(middle)).then_some((foot, gap))
        })
        .collect();
    let opens = |at: usize| near[at].is_some() && near[(at + count - 1) % count].is_none();
    let Some(first) = (0..count)
        .find(|at| opens(*at))
        .or_else(|| near.iter().all(Option::is_some).then_some(0))
    else {
        return;
    };
    let mut run = Vec::new();
    for step in 0..=count {
        let at = (first + step) % count;
        if let (Some((foot, gap)), true) = (near[at], step < count) {
            run.push((at, foot, gap));
        } else if !run.is_empty() {
            webs.push(patch(opening, &run, height, least));
            run.clear();
        }
    }
}

/// Outline, bore and structure loops of the region.
fn loops(region: &Region) -> Vec<&[Point]> {
    let mut all: Vec<&[Point]> = vec![&region.outer];
    if let Some(bore) = &region.bore {
        all.push(&bore.points);
    }
    if let Some(part) = &region.adjoining {
        all.push(&part.outer);
        if let Some(inner) = &part.inner {
            all.push(inner);
        }
    }
    all
}

/// Openings of the bolt in the body: its hole and, in the uppermost body
/// `top`, where the counterbore is cut, the counterbore.
fn openings(frame: &Frame, bolt: usize, body: usize, top: usize) -> Vec<&[Point]> {
    let rings = &frame.bolts[bolt];
    let mut found: Vec<&[Point]> = vec![&rings.hole.points];
    if let (Some((sink, _)), true) = (&rings.counterbore, body == top) {
        found.push(&sink.points);
    }
    found
}

/// Whether the openings of two bolts come close enough for a web: the gap
/// between their outermost reaches is below `THIN` times the edge length
/// the field asks between them.
fn facing(frame: &Frame, field: &Field, [one, two]: [usize; 2]) -> bool {
    let reach = |bolt: usize| {
        let rings = &frame.bolts[bolt];
        let sink = rings.counterbore.as_ref().map_or(0.0, |sink| sink.0.reach);
        rings.hole.reach.max(sink)
    };
    let [from, to] = [frame.bolts[one].hole.center, frame.bolts[two].hole.center];
    let middle = [(from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0];
    distance(from, to) - reach(one) - reach(two) < THIN * field.size(middle)
}

/// All thin webs between the openings of the bolts (holes and
/// counterbores) and the loops of the bodies they pass through, and
/// between the openings of two bolts in the same body. A web between two
/// bolts gets one patch, from the bolt that comes first.
pub fn webs(frame: &Frame, field: &Field) -> Vec<Web> {
    let mut webs = Vec::new();
    let top = frame.regions.len() - 1;
    for (body, region) in frame.regions.iter().enumerate() {
        let Some((height, _)) = field.layers.get(body) else {
            continue;
        };
        for (at, bolt) in region.bolts.iter().enumerate() {
            let diameter = 2.0 * frame.bolts[*bolt].hole.radius;
            let mut faced: Vec<(&[Point], f64)> = loops(region)
                .into_iter()
                .map(|outline| (outline, LEAST * diameter))
                .collect();
            for other in &region.bolts[at + 1..] {
                if facing(frame, field, [*bolt, *other]) {
                    let theirs = openings(frame, *other, body, top).into_iter();
                    faced.extend(theirs.map(|opening| (opening, LEAST_BETWEEN * diameter)));
                }
            }
            for (outline, least) in faced {
                for opening in openings(frame, *bolt, body, top) {
                    patches(field, [opening, outline], *height, least, &mut webs);
                }
            }
        }
    }
    webs
}
