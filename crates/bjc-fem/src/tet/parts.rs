// BoltJointCheck - crates/bjc-fem/src/tet/parts.rs
// Shell of one body or structure: its faces and the walls between them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Two chains of different sheets of one part bound one wall when they run
//! on the same circle of the joint or their smallest corners coincide. Every chain of the bottom sheet is paired
//! first; what is left pairs among the upper sheets. A chain whose points
//! keep one distance from the centre of a circle of the joint runs on that
//! circle. Walls along the holes of the first body of a tapped joint break
//! at the end of the engaged thread, walls along the holes of countersunk
//! heads at the depths of their cones.

use bjc_core::model::Joint;

use crate::bolt_sets::engagement;
use crate::finding::Finding;
use crate::frame::Frame;
use crate::outline::{area, Point};
use crate::tet::chains::guide;
use crate::tet::field::Field;
use crate::tet::level::Level;
use crate::tet::marks::{along, circle_of, mark, partner};
use crate::tet::sheets::Sheet;
use crate::tet::shell::{Face, Part, Shell, Store};
use crate::tet::sink::cone_stops;
use crate::tet::unroll::Guide;
use crate::tet::wall::{wall, Side};

/// One sheet placed in its level: the level, its triangles and chains.
pub struct Placed {
    pub sheet: Sheet,
    pub level: usize,
    pub triangles: Vec<[usize; 3]>,
    pub chains: Vec<Vec<usize>>,
}

pub struct Context<'a> {
    pub levels: &'a [Level],
    pub field: &'a Field,
    pub joint: &'a Joint,
    pub frame: &'a Frame,
    pub circles: &'a [(Point, f64)],
    pub floor: f64,
}

fn guide_of(context: &Context, sides: [Side; 2]) -> Guide {
    let points = sides.map(|side| -> Vec<Point> {
        let plane = &context.levels[side.level];
        side.chain
            .iter()
            .map(|vertex| plane.points[*vertex])
            .collect()
    });
    let found = circle_of(context, &points[1])
        .filter(|circle| circle_of(context, &points[0]) == Some(*circle));
    if let Some(circle) = found {
        let (center, radius) = context.circles[circle];
        let reach = points
            .each_ref()
            .map(|points| crate::tet::marks::reach(points, center).unwrap_or(radius));
        let first = points[1][0];
        return Guide::Circle {
            center,
            radius,
            start: (first[1] - center[1]).atan2(first[0] - center[0]),
            turn: area(&points[1]).signum(),
            reach,
        };
    }
    Guide::Polygon(guide(
        &context.levels[sides[1].level].points,
        sides[1].chain,
    ))
}

/// Ends of engaged threads on a wall of the part along the points.
fn thread_stops(context: &Context, part: Part, points: &[Point]) -> Vec<f64> {
    let joint = context.joint;
    if part != Part::Body(0) || joint.assembly.has_nut() {
        return Vec::new();
    }
    let placed = joint.bolts();
    let on_hole = |bolt: &&usize| along(points, &context.frame.bolts[**bolt].hole);
    let bolts = context.frame.regions[0].bolts.iter().filter(on_hole);
    bolts
        .map(|bolt| -engagement(joint, placed[*bolt].fastener))
        .collect()
}

pub fn part_shell(
    store: &mut Store,
    context: &Context,
    mine: &[&Placed],
) -> Result<Shell, Finding> {
    let levels = context.levels;
    let part = mine[0].sheet.part;
    let body = match part {
        Part::Body(body) | Part::Adjoining(body) => body,
    };
    let open = Finding::OpenSurface { body };
    let mut shell = Shell {
        part,
        triangles: Vec::new(),
        faces: Vec::new(),
    };
    for placed in mine {
        for [a, b, c] in &placed.triangles {
            let corners = if placed.sheet.face == Face::Bottom {
                [*a, *b, *c]
            } else {
                [*a, *c, *b]
            };
            shell
                .triangles
                .push(corners.map(|vertex| store.level_point(levels, placed.level, vertex)));
            shell.faces.push(placed.sheet.face);
        }
    }
    let mut free: Vec<(usize, usize, [u64; 2])> = Vec::new();
    for (index, placed) in mine.iter().enumerate() {
        for (at, chain) in placed.chains.iter().enumerate() {
            let found = mark(context, placed.level, chain).ok_or(open.clone())?;
            free.push((index, at, found));
        }
    }
    let bottom = mine
        .iter()
        .position(|placed| placed.sheet.face == Face::Bottom)
        .ok_or(open.clone())?;
    let height = |index: usize| levels[mine[index].level].height;
    while let Some(next) = free
        .iter()
        .position(|entry| entry.0 == bottom)
        .or_else(|| (!free.is_empty()).then_some(0))
    {
        let (sheet, at, mark) = free.swap_remove(next);
        let Some(partner) = partner(context, &free, sheet, mark) else {
            crate::trace::line(|| {
                let [x, z] = mark.map(f64::from_bits);
                let others: Vec<(f64, [u64; 2], usize)> = free
                    .iter()
                    .map(|entry| {
                        (
                            height(entry.0),
                            entry.2,
                            mine[entry.0].chains[entry.1].len(),
                        )
                    })
                    .collect();
                format!(
                    "{part:?}: chain at ({x:.3}, {z:.3}) at {} has no partner; free {others:?}",
                    height(sheet)
                )
            });
            return Err(open);
        };
        let (other, there, _) = free.swap_remove(partner);
        let ends = [(sheet, at), (other, there)];
        let [low, high] = if height(sheet) < height(other) {
            ends
        } else {
            [ends[1], ends[0]]
        };
        let side = |(index, chain): (usize, usize)| Side {
            level: mine[index].level,
            chain: &mine[index].chains[chain],
        };
        let sides = [side(low), side(high)];
        let upper: Vec<Point> = sides[1]
            .chain
            .iter()
            .map(|vertex| levels[sides[1].level].points[*vertex])
            .collect();
        let mut stops = thread_stops(context, part, &upper);
        stops.extend(cone_stops(context, part, &upper));
        let triangles = wall(
            store,
            levels,
            context.field,
            sides,
            guide_of(context, sides),
            &stops,
            context.floor,
        )?;
        shell.faces.extend(triangles.iter().map(|_| Face::Wall));
        shell.triangles.extend(triangles);
    }
    Ok(shell)
}
