// BoltJointCheck - crates/bjc-fem/src/tet/surface.rs
// Surface mesh of all bodies and structures of a joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sheets at one height share one level triangulation, so the faces of two
//! bodies at an interface, and of a body and its structure, consist of the
//! same triangles on the same points. Every chain of the bottom sheet of a
//! part rises as a wall to the upper sheet with the same chain; the chains
//! left over pair among the upper sheets as the steps down into the
//! counterbores. A wall whose chains lie on one circle is a cylinder, every
//! other wall runs flat between the corners of its upper chain.

use std::time::Instant;

use bjc_core::model::Joint;

use crate::finding::Finding;
use crate::frame::{frame_within, Frame};
use crate::frame_weld::OUTLINE_REACH;
use crate::outline::Point;
use crate::settings::MeshSettings;
use crate::tet::chains::chains;
use crate::tet::curves::{Curve, Shapes};
use crate::tet::field::{Field, Grade};
use crate::tet::imprint::imprint;
use crate::tet::level::{level, Level};
use crate::tet::parts::{part_shell, Context, Placed};
use crate::tet::seat::seat;
use crate::tet::sheets::{holds, sheet_curves, sheets, Sheet};
use crate::tet::shell::{Part, Shell, Store};
use crate::tet::volume::{too_many, POINT_LIMIT};
use crate::tet::web::webs;

/// Closed shells of all bodies and structures over common points.
#[derive(Debug, Clone)]
pub struct Surface {
    pub field: Field,
    pub frame: Frame,
    pub shapes: Shapes,
    pub levels: Vec<Level>,
    pub points: Vec<[f64; 3]>,
    pub shells: Vec<Shell>,
    pub seconds: f64,
}

/// Smallest spacing and smallest square root of a triangle area.
fn floor(frame: &Frame, field: &Field) -> f64 {
    let holes = frame.bolts.iter().map(|bolt| bolt.hole.radius / 40.0);
    let joined = frame.finest.map_or(f64::MAX, |reach| reach / 10.0);
    holes.fold(field.smallest() / 10.0, f64::min).min(joined)
}

fn levels(
    joint: &Joint,
    shapes: &Shapes,
    field: &Field,
    all: &[Sheet],
    floor: f64,
) -> Result<Vec<Level>, Finding> {
    let mut heights: Vec<f64> = all.iter().map(|sheet| sheet.height).collect();
    heights.sort_by(f64::total_cmp);
    heights.dedup();
    let mut result = Vec::with_capacity(heights.len());
    for height in heights {
        let here: Vec<&Sheet> = all.iter().filter(|sheet| sheet.height == height).collect();
        let mut curves: Vec<&Curve> = Vec::new();
        for sheet in &here {
            for curve in sheet_curves(joint, shapes, sheet) {
                if !curves.iter().any(|known| known.same(curve)) {
                    curves.push(curve);
                }
            }
        }
        let inside = |point: Point| here.iter().any(|sheet| holds(shapes, sheet, point));
        result.push(level(&curves, field, height, floor, &inside)?);
    }
    Ok(result)
}

/// Distance, as share of the largest edge length, below which outlines join:
/// a strip between two outlines thinner than that would need elements far
/// below the edge length there, and the tetrahedra cannot close the wedges
/// where such outlines meet. Bearing rings keep the reach of the extruding
/// mesher, since they bound the contact faces.
const REACH: f64 = 0.3;

/// The frame of the joint at the grade and the largest edge length.
pub fn frame_of(
    joint: &Joint,
    grade: Grade,
    hole_segments: usize,
) -> Result<(Frame, f64), Finding> {
    let largest = Field::new(joint, grade).largest();
    let settings = MeshSettings {
        size: largest,
        layer: largest,
        ..MeshSettings::for_joint(joint, 16.0, hole_segments)
    };
    settings.checked()?;
    let reach = [REACH * largest, OUTLINE_REACH * largest];
    Ok((frame_within(joint, &settings, reach)?, largest))
}

/// The surface mesh of the joint at the grade.
pub fn surface(joint: &Joint, grade: Grade, hole_segments: usize) -> Result<Surface, Finding> {
    let start = Instant::now();
    if joint.bodies.is_empty() {
        return Err(Finding::NoBodies);
    }
    let mut field = Field::new(joint, grade);
    let (frame, _) = frame_of(joint, grade, hole_segments)?;
    field.webs = webs(&frame, &field);
    let mut shapes = Shapes::new(joint, &frame);
    let floor = floor(&frame, &field);
    imprint(&mut shapes, floor);
    seat(&mut shapes);
    let all = sheets(joint, &frame)?;
    let levels = levels(joint, &shapes, &field, &all, floor)?;
    let mut placed = Vec::with_capacity(all.len());
    for sheet in &all {
        let index = levels
            .iter()
            .position(|plane| plane.height == sheet.height)
            .unwrap_or(0);
        let plane = &levels[index];
        let held: Vec<bool> = plane
            .probes
            .iter()
            .map(|probe| holds(&shapes, sheet, *probe))
            .collect();
        let triangles: Vec<[usize; 3]> = (0..plane.triangles.len())
            .filter(|at| held[plane.areas[*at]])
            .map(|at| plane.triangles[at])
            .collect();
        let body = match sheet.part {
            Part::Body(body) | Part::Adjoining(body) => body,
        };
        if triangles.is_empty() {
            return Err(Finding::EmptyBody { body });
        }
        let chains = chains(&triangles).map_err(|vertex| {
            let [x, z] = plane.points[vertex];
            crate::trace::line(|| format!("{sheet:?}: chains touch at ({x:.3}, {z:.3})"));
            Finding::OpenSurface { body }
        })?;
        placed.push(Placed {
            sheet: *sheet,
            level: index,
            triangles,
            chains,
        });
    }
    let mut parts: Vec<Part> = all.iter().map(|sheet| sheet.part).collect();
    parts.dedup();
    let mut store = Store::default();
    let mut shells = Vec::with_capacity(parts.len());
    let circles = shapes.circles();
    for part in parts {
        let mine: Vec<&Placed> = placed
            .iter()
            .filter(|entry| entry.sheet.part == part)
            .collect();
        let context = Context {
            levels: &levels,
            field: &field,
            joint,
            frame: &frame,
            circles: &circles,
            floor,
        };
        shells.push(part_shell(&mut store, &context, &mine)?);
    }
    if store.points.len() > POINT_LIMIT {
        return Err(too_many(store.points.len()));
    }
    Ok(Surface {
        field,
        frame,
        shapes,
        levels,
        points: store.points,
        shells,
        seconds: start.elapsed().as_secs_f64(),
    })
}
