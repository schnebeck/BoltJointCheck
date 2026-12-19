// BoltJointCheck - crates/bjc-fem/src/tet/sheets.rs
// Horizontal faces of the bodies and structures and the loops they need.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every body has a bottom and a top sheet; the top of the last body leaves
//! out the counterbores, whose floors are sheets of their own. A structure
//! has a bottom and a top sheet over its cross-section within its body.
//! Besides the curves of its part a sheet carries the bearing circles that
//! rest on it: head and counterbore circles on the last body, nut circles
//! under the first body of a through-bolted joint. A body with a ring
//! groove leaves the groove out of its top sheet and has its floor as a
//! sheet of its own (see `groove`).

use bjc_core::adjoining::span;
use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;

use crate::finding::Finding;
use crate::frame::Frame;
use crate::outline::Point;
use crate::tet::curves::{BoltCurves, Curve, Shapes};
use crate::tet::shell::{Face, Part};

/// Points on a hole circle tested against the cross-section of a structure.
const PROBES: usize = 64;

/// Which share of the plan of its part a sheet covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cover {
    All,
    /// All but the counterbores.
    Open,
    /// The floor of the counterbore of the bolt.
    Sunk(usize),
    /// All but the ring groove of the body.
    Ungrooved,
    /// The floor of the ring groove of the body.
    Groove,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    pub part: Part,
    pub face: Face,
    pub height: f64,
    pub cover: Cover,
}

fn body_of(part: Part) -> usize {
    match part {
        Part::Body(body) | Part::Adjoining(body) => body,
    }
}

/// All sheets of the joint, bodies first.
pub fn sheets(joint: &Joint, frame: &Frame) -> Result<Vec<Sheet>, Finding> {
    let spans = stack_layers(joint);
    let last = spans.len() - 1;
    let mut result = Vec::new();
    for (body, [low, high]) in spans.iter().copied().enumerate() {
        let part = Part::Body(body);
        let groove = frame_groove(joint, body);
        let open = if body == last {
            Cover::Open
        } else if groove.is_some() {
            Cover::Ungrooved
        } else {
            Cover::All
        };
        result.push(Sheet {
            part,
            face: Face::Bottom,
            height: low,
            cover: Cover::All,
        });
        result.push(Sheet {
            part,
            face: Face::Top,
            height: high,
            cover: open,
        });
        if let Some(depth) = groove {
            if high - depth <= low {
                return Err(Finding::BodySize { body });
            }
            result.push(Sheet {
                part,
                face: Face::Top,
                height: high - depth,
                cover: Cover::Groove,
            });
        }
        if body != last {
            continue;
        }
        for bolt in &frame.regions[body].bolts {
            let Some((_, depth)) = &frame.bolts[*bolt].counterbore else {
                continue;
            };
            if high - depth <= low {
                return Err(Finding::BodySize { body });
            }
            result.push(Sheet {
                part,
                face: Face::Top,
                height: high - depth,
                cover: Cover::Sunk(*bolt),
            });
        }
    }
    for body in 0..spans.len() {
        let (Some([low, high]), Some(_)) = (span(joint, body), &frame.regions[body].adjoining)
        else {
            continue;
        };
        let part = Part::Adjoining(body);
        result.push(Sheet {
            part,
            face: Face::Bottom,
            height: low,
            cover: Cover::All,
        });
        result.push(Sheet {
            part,
            face: Face::Top,
            height: high,
            cover: Cover::All,
        });
    }
    Ok(result)
}

/// Depth of the ring groove in the upper face of a body below the last.
fn frame_groove(joint: &Joint, body: usize) -> Option<f64> {
    let below_last = body + 1 < joint.bodies.len();
    let groove = joint.bodies[body].groove.filter(|_| below_last)?;
    Some(groove.depth)
}

/// Whether the plan point lies in the material of the sheet.
pub fn holds(shapes: &Shapes, sheet: &Sheet, point: Point) -> bool {
    let body = body_of(sheet.part);
    let carried = match sheet.part {
        Part::Body(_) => true,
        Part::Adjoining(_) => shapes.in_adjoining(body, point),
    };
    let bolts = &shapes.bodies[body].bolts;
    let covered = match sheet.cover {
        Cover::All => true,
        Cover::Open => !bolts.iter().any(|bolt| shapes.in_sink(*bolt, point)),
        Cover::Sunk(bolt) => shapes.in_sink(bolt, point),
        Cover::Ungrooved => !shapes.in_groove(body, point),
        Cover::Groove => shapes.in_groove(body, point),
    };
    carried && covered && shapes.in_body(body, point)
}

/// Whether the hole reaches into the cross-section of the structure of the
/// body: its centre or one of `PROBES` points on its circle lies there.
fn crosses(shapes: &Shapes, body: usize, hole: &Curve) -> bool {
    let Curve::Circle { center, radius, .. } = hole else {
        return true;
    };
    let probe = |at: usize| {
        let angle = std::f64::consts::TAU * at as f64 / PROBES as f64;
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
        ]
    };
    shapes.in_adjoining(body, *center) || (0..PROBES).any(|at| shapes.in_adjoining(body, probe(at)))
}

/// Curves the triangulation needs for the sheet.
pub fn sheet_curves<'a>(joint: &Joint, shapes: &'a Shapes, sheet: &Sheet) -> Vec<&'a Curve> {
    let body = body_of(sheet.part);
    let curves = &shapes.bodies[body];
    let mut result = vec![&curves.outer];
    result.extend(curves.bore.iter());
    let bolts: Vec<&BoltCurves> = curves
        .bolts
        .iter()
        .map(|bolt| &shapes.bolts[*bolt])
        .collect();
    let body_part = sheet.part == Part::Body(body);
    let crossing = |bolt: &&&BoltCurves| body_part || crosses(shapes, body, &bolt.hole);
    result.extend(bolts.iter().filter(crossing).map(|bolt| &bolt.hole));
    if let (Part::Adjoining(_), Some((outer, inner))) = (sheet.part, &curves.adjoining) {
        result.push(outer);
        result.extend(inner.iter());
    }
    let last = body + 1 == joint.bodies.len();
    let grooved = shapes.grooves[body].as_ref();
    if let (Part::Body(_), Face::Top, Some(groove)) = (sheet.part, sheet.face, grooved) {
        result.extend(groove.curves());
    }
    let chamfers = bolts.iter().filter_map(|bolt| bolt.chamfer.as_ref());
    if sheet.part == Part::Body(body) && last && sheet.face == Face::Top {
        result.extend(bolts.iter().map(|bolt| &bolt.head));
        result.extend(chamfers.clone());
        result.extend(
            bolts
                .iter()
                .filter_map(|bolt| bolt.sink.as_ref())
                .map(|(sink, _)| sink),
        );
    }
    let under = sheet.part == Part::Body(0) && sheet.face == Face::Bottom;
    if under && joint.assembly.has_nut() {
        result.extend(bolts.iter().map(|bolt| &bolt.nut));
        result.extend(chamfers);
    }
    result
}
