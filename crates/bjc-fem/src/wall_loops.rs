// BoltJointCheck - crates/bjc-fem/src/wall_loops.rs
// The loop of a body that every upright face of its mesh stands on.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! An upright face stands on the outline, on a bore, on the wall of a hole,
//! a counterbore or a groove, or on the structure of its body. It belongs
//! to the loop nearest to its corners. No tolerance decides, so a thin tube
//! keeps its two walls apart, a hole next to the rim stays out of the
//! outline, and an outline that the mesher moved onto a nearby loop keeps
//! its faces. Rectangles count with the corners the mesh gave them. A
//! circle counts as the circle or as its polygon, whichever is nearer.

use bjc_core::adjoining::Outline;
use bjc_core::model::{Joint, ShapeKind};

use crate::frame::Region;
use crate::mesh::Mesh;
use crate::outline::{rectangle, Point};

/// What an upright face belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wall {
    Outer,
    Bore,
    StructureOuter,
    StructureInner,
    /// Holes, counterbores and grooves.
    Other,
}

/// A loop in the plan: a circle, a polygon or both.
struct Loop {
    wall: Wall,
    circle: Option<(Point, f64)>,
    polygon: Vec<Point>,
}

/// Distance of the point from the segment.
fn from_edge(point: Point, [a, b]: [Point; 2]) -> f64 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let to = [point[0] - a[0], point[1] - a[1]];
    let length = along[0].powi(2) + along[1].powi(2);
    let share = if length > 0.0 {
        ((to[0] * along[0] + to[1] * along[1]) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (to[0] - share * along[0]).hypot(to[1] - share * along[1])
}

impl Loop {
    fn round(wall: Wall, center: Point, radius: f64, polygon: &[Point]) -> Loop {
        Loop {
            wall,
            circle: Some((center, radius)),
            polygon: polygon.to_vec(),
        }
    }

    /// The outline with the corners of the mesh, where it has some.
    fn traced(wall: Wall, outline: &Outline, meshed: Option<&Vec<Point>>) -> Loop {
        let points = meshed.map_or(&[][..], Vec::as_slice);
        match *outline {
            Outline::Circle { center, radius } => Loop::round(wall, center, radius, points),
            Outline::Rectangle { center, half } => Loop {
                wall,
                circle: None,
                polygon: match points {
                    [] => rectangle(center, half),
                    _ => points.to_vec(),
                },
            },
        }
    }

    fn distance(&self, point: Point) -> f64 {
        let round = self.circle.map(|(center, radius)| {
            ((point[0] - center[0]).hypot(point[1] - center[1]) - radius).abs()
        });
        let count = self.polygon.len();
        let edges = (0..count).map(|at| [self.polygon[at], self.polygon[(at + 1) % count]]);
        let flat = edges.map(|edge| from_edge(point, edge));
        flat.chain(round).fold(f64::MAX, f64::min)
    }
}

/// The loops of one body, those of its structure apart.
pub(crate) struct Walls {
    own: Vec<Loop>,
    structure: Vec<Loop>,
}

impl Walls {
    pub(crate) fn new(mesh: &Mesh, joint: &Joint, index: usize) -> Walls {
        let body = &joint.bodies[index];
        let region: Option<&Region> = mesh.frame.regions.get(index);
        let center = [body.x, body.z];
        let outer = match body.shape {
            ShapeKind::Rectangle => Outline::Rectangle {
                center,
                half: [body.size_a / 2.0, body.size_b / 2.0],
            },
            ShapeKind::Disc | ShapeKind::Ring => Outline::Circle {
                center,
                radius: body.size_a / 2.0,
            },
        };
        let mut own = vec![Loop::traced(
            Wall::Outer,
            &outer,
            region.map(|region| &region.outer),
        )];
        if body.shape == ShapeKind::Ring {
            let meshed = region.and_then(|region| region.bore.as_ref());
            let points = meshed.map_or(&[][..], |bore| bore.points.as_slice());
            own.push(Loop::round(Wall::Bore, center, body.size_b / 2.0, points));
        }
        for (bolt, place) in joint.bolts().iter().enumerate() {
            let kind = &joint.fasteners[place.fastener];
            let axis = [place.x, place.z];
            let rings = mesh.frame.bolts.get(bolt);
            let hole = rings.map_or(&[][..], |rings| rings.hole.points.as_slice());
            own.push(Loop::round(
                Wall::Other,
                axis,
                kind.hole_diameter / 2.0,
                hole,
            ));
            let sink = rings.and_then(|rings| rings.counterbore.as_ref());
            if let Some((sink, _)) = sink {
                own.push(Loop::round(Wall::Other, axis, sink.radius, &sink.points));
            } else if let Some(bore) = kind.counterbore {
                own.push(Loop::round(Wall::Other, axis, bore.diameter / 2.0, &[]));
            }
        }
        if let Some(groove) = body.groove {
            for radius in [groove.inner(), groove.outer()] {
                own.push(Loop::round(Wall::Other, center, radius, &[]));
            }
        }
        let mut structure = Vec::new();
        if let Some(part) = body.adjoining {
            let loops = region.and_then(|region| region.adjoining.as_ref());
            structure.push(Loop::traced(
                Wall::StructureOuter,
                &part.outer(body.shape),
                loops.map(|loops| &loops.outer),
            ));
            if let Some(inner) = part.inner(body.shape) {
                structure.push(Loop::traced(
                    Wall::StructureInner,
                    &inner,
                    loops.and_then(|loops| loops.inner.as_ref()),
                ));
            }
        }
        Walls { own, structure }
    }

    /// What the face with these corners belongs to; `structure` tells
    /// whether it lies at the height of the structure.
    pub(crate) fn of(&self, corners: [Point; 3], structure: bool) -> Wall {
        let loops = if structure {
            &self.structure
        } else {
            &self.own
        };
        let far = |item: &Loop| {
            let each = corners.map(|corner| item.distance(corner));
            each.into_iter().fold(0.0, f64::max)
        };
        let nearest = loops
            .iter()
            .min_by(|one, other| far(one).total_cmp(&far(other)));
        nearest.map_or(Wall::Other, |item| item.wall)
    }
}
