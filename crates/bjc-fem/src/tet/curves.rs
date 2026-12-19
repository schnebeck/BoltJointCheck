// BoltJointCheck - crates/bjc-fem/src/tet/curves.rs
// Exact plan curves of the bodies, structures and bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The frame describes every circle as a regular polygon with the area of
//! the circle. The free mesher takes the circle itself instead: it places
//! points along it by the size field and meshes the walls on it as
//! cylinders. Outlines come from the shapes of the bodies and structures,
//! bolt circles from the rings of the frame; rectangles stay polygons, and
//! so does every loop the frame joined to another (see `imprint`). Each
//! circle keeps its frame polygon for that test.

use bjc_core::adjoining::Outline;
use bjc_core::model::{Body, Joint, ShapeKind};

use crate::frame::Frame;
use crate::outline::{contains, distance, rectangle, Point, Ring};
use crate::tet::groove::{grooves, GrooveCurves};

#[derive(Debug, Clone, PartialEq)]
pub enum Curve {
    Polygon(Vec<Point>),
    /// A circle with the polygon the frame gives it, which takes its place
    /// where that polygon meets another loop.
    Circle {
        center: Point,
        radius: f64,
        polygon: Vec<Point>,
    },
}

impl Curve {
    /// Whether both curves bound the same region: equal polygons, or circles
    /// of equal centre and radius whatever their frame polygons.
    pub fn same(&self, other: &Curve) -> bool {
        match (self, other) {
            (Curve::Polygon(one), Curve::Polygon(two)) => one == two,
            (
                Curve::Circle { center, radius, .. },
                Curve::Circle {
                    center: there,
                    radius: size,
                    ..
                },
            ) => center == there && radius == size,
            _ => false,
        }
    }

    pub fn contains(&self, point: Point) -> bool {
        match self {
            Curve::Polygon(points) => contains(points, point),
            Curve::Circle { center, radius, .. } => distance(*center, point) < *radius,
        }
    }
}

/// Curves of one body: outline, bore and structure loops.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyCurves {
    pub outer: Curve,
    pub bore: Option<Curve>,
    pub adjoining: Option<(Curve, Option<Curve>)>,
    pub bolts: Vec<usize>,
}

/// Curves of one bolt.
#[derive(Debug, Clone, PartialEq)]
pub struct BoltCurves {
    pub hole: Curve,
    pub head: Curve,
    pub nut: Curve,
    pub sink: Option<(Curve, f64)>,
    /// Ring of a chamfer at the hole, on the faces under head and nut.
    pub chamfer: Option<Curve>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shapes {
    pub bodies: Vec<BodyCurves>,
    pub bolts: Vec<BoltCurves>,
    /// The ring groove in the upper face of each body.
    pub grooves: Vec<Option<GrooveCurves>>,
}

/// The circle with the polygon the frame gives it; the circle takes that
/// polygon where it meets another loop (see `imprint`).
fn traced(center: Point, radius: f64, points: &[Point]) -> Curve {
    Curve::Circle {
        center,
        radius,
        polygon: points.to_vec(),
    }
}

fn ring_curve(ring: &Ring) -> Curve {
    traced(ring.center, ring.radius, &ring.points)
}

/// The loop of a structure: its circle or rectangle where the frame left
/// it, the joined polygon otherwise.
fn joined(outline: Outline, points: &[Point]) -> Curve {
    match outline {
        Outline::Circle { center, radius } => traced(center, radius, points),
        Outline::Rectangle { .. } => Curve::Polygon(points.to_vec()),
    }
}

fn curve(outline: Outline) -> Curve {
    match outline {
        Outline::Rectangle { center, half } => Curve::Polygon(rectangle(center, half)),
        Outline::Circle { center, radius } => Curve::Circle {
            center,
            radius,
            polygon: Vec::new(),
        },
    }
}

impl Shapes {
    /// Bodies and structures from the joint, bolts from the frame.
    pub fn new(joint: &Joint, frame: &Frame) -> Shapes {
        let body = |(body, region): (&Body, &crate::frame::Region)| {
            let center = [body.x, body.z];
            let outer = match body.shape {
                ShapeKind::Rectangle => Curve::Polygon(region.outer.clone()),
                ShapeKind::Disc | ShapeKind::Ring => {
                    traced(center, body.size_a / 2.0, &region.outer)
                }
            };
            let bore = region
                .bore
                .as_ref()
                .map(|ring| traced(center, body.size_b / 2.0, &ring.points));
            let adjoining = body
                .adjoining
                .zip(region.adjoining.as_ref())
                .map(|(part, loops)| {
                    let inner = match (part.inner(body.shape), &loops.inner) {
                        (Some(outline), Some(points)) => Some(joined(outline, points)),
                        (outline, _) => outline.map(curve),
                    };
                    (joined(part.outer(body.shape), &loops.outer), inner)
                });
            BodyCurves {
                outer,
                bore,
                adjoining,
                bolts: region.bolts.clone(),
            }
        };
        let bolt = |rings: &crate::frame::BoltRings| BoltCurves {
            hole: ring_curve(&rings.hole),
            head: ring_curve(&rings.head),
            nut: ring_curve(rings.nut_ring()),
            sink: rings
                .counterbore
                .as_ref()
                .map(|(ring, depth)| (ring_curve(ring), *depth)),
            chamfer: rings.chamfer.as_ref().map(ring_curve),
        };
        Shapes {
            bodies: joint.bodies.iter().zip(&frame.regions).map(body).collect(),
            bolts: frame.bolts.iter().map(bolt).collect(),
            grooves: grooves(joint),
        }
    }

    /// Whether the point lies in the material of the body.
    pub fn in_body(&self, body: usize, point: Point) -> bool {
        let curves = &self.bodies[body];
        let bored = curves
            .bore
            .as_ref()
            .is_some_and(|bore| bore.contains(point));
        let drilled = curves
            .bolts
            .iter()
            .any(|bolt| self.bolts[*bolt].hole.contains(point));
        curves.outer.contains(point) && !bored && !drilled
    }

    /// Whether the point lies in the cross-section of the structure.
    pub fn in_adjoining(&self, body: usize, point: Point) -> bool {
        self.bodies[body]
            .adjoining
            .as_ref()
            .is_some_and(|(outer, inner)| {
                outer.contains(point) && !inner.as_ref().is_some_and(|inner| inner.contains(point))
            })
    }

    /// Whether the point lies in the opening of the groove of the body.
    pub fn in_groove(&self, body: usize, point: Point) -> bool {
        self.grooves[body]
            .as_ref()
            .is_some_and(|groove| groove.contains(point))
    }

    /// Whether the point lies in the counterbore of the bolt.
    pub fn in_sink(&self, bolt: usize, point: Point) -> bool {
        self.bolts[bolt]
            .sink
            .as_ref()
            .is_some_and(|(sink, _)| sink.contains(point))
    }

    /// All circles: centre and radius.
    pub fn circles(&self) -> Vec<(Point, f64)> {
        let mut all: Vec<&Curve> = Vec::new();
        for body in &self.bodies {
            all.push(&body.outer);
            all.extend(body.bore.iter());
            if let Some((outer, inner)) = &body.adjoining {
                all.push(outer);
                all.extend(inner.iter());
            }
        }
        for bolt in &self.bolts {
            all.extend([&bolt.hole, &bolt.head, &bolt.nut]);
            all.extend(bolt.sink.iter().map(|(sink, _)| sink));
            all.extend(bolt.chamfer.iter());
        }
        for groove in self.grooves.iter().flatten() {
            all.extend(groove.curves());
        }
        let circle = |curve: &&Curve| match curve {
            Curve::Circle { center, radius, .. } => Some((*center, *radius)),
            Curve::Polygon(_) => None,
        };
        all.iter().filter_map(circle).collect()
    }
}
