// BoltJointCheck - crates/bjc-fem/src/tet/field.rs
// Size field of the free mesh, relative to the bolt diameters.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every bolt with the nominal diameter d wishes the edge length
//! min(low d + growth s, high d) at the distance s from its zone: the
//! cylinder of its widest bearing circle over the height of the stack. The
//! field takes the smallest wish of all bolts and never exceeds `share`
//! times the extent of the joint, the larger of plan size and stack height.
//! Within the height of a body it never exceeds `depth` times the body's
//! thickness, so plates bend with enough elements across; beyond the stack
//! the nearest body bounds it. A ring groove wishes `GROOVE_SHARE` of the
//! smaller of its width and depth at its cross-section, growing with the
//! distance from it as the bolts' wish does. The cone of a countersink
//! wishes its own edge length in the same way (see `sink`).

use bjc_core::geometry::{joint_bounds, stack_layers};
use bjc_core::model::Joint;

use crate::outline::{distance, Point};
use crate::tet::groove::apart;
use crate::tet::sink::cone_patches;
use crate::tet::web::Web;

/// Growth of the bound of a body per length beyond its faces.
const SLOPE: f64 = 1.0;
/// Edge length at a ring groove as share of the smaller of width and depth.
const GROOVE_SHARE: f64 = 1.0;

/// Factors of the size field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grade {
    /// Edge length at the bearing circle, in bolt diameters.
    pub low: f64,
    /// Largest edge length, in bolt diameters.
    pub high: f64,
    /// Growth of the edge length per length away from the bearing circle.
    pub growth: f64,
    /// Largest edge length as share of the extent of the joint.
    pub share: f64,
    /// Largest edge length within a body, in body thicknesses.
    pub depth: f64,
    /// Whether the bearing rings of head and nut get edges of their width
    /// (see `bearing`).
    pub bearing: bool,
    /// Distance, as share of the largest edge length, below which two
    /// outlines join into one.
    pub reach: f64,
}

impl Grade {
    /// Reach of the outlines that the mesher starts with.
    pub const NARROW: f64 = 0.1;
    /// Reach for a joint whose mesh does not close otherwise: a strip
    /// between two outlines much thinner than the edges can leave wedges
    /// that no tetrahedron fits.
    pub const WIDE: f64 = 0.3;

    pub const COARSE: Grade = Grade {
        low: 0.7,
        high: 2.5,
        growth: 0.5,
        share: 0.25,
        depth: 1.0,
        bearing: true,
        reach: Grade::NARROW,
    };
    pub const FINE: Grade = Grade {
        low: 0.38,
        high: 1.95,
        growth: 0.43,
        share: 0.25,
        depth: 1.0,
        bearing: true,
        reach: Grade::NARROW,
    };
}

/// The bolt zone: axis in the plan, radius of the widest bearing circle and
/// nominal diameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Zone {
    pub center: Point,
    pub reach: f64,
    pub diameter: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub grade: Grade,
    pub cap: f64,
    pub zones: Vec<Zone>,
    /// Lowest and highest y of the stack.
    pub span: [f64; 2],
    /// Lowest and highest y of every body with its largest edge length.
    pub layers: Vec<([f64; 2], f64)>,
    /// Ring grooves, cones of countersinks and bearing rings of heads and
    /// nuts (see `bearing`): centre, inner and outer radius, lowest and
    /// highest y and the edge length there.
    pub grooves: Vec<(Point, [f64; 2], [f64; 2], f64)>,
    /// Thin webs between openings and outlines (see `web`).
    pub webs: Vec<Web>,
}

impl Field {
    pub fn new(joint: &Joint, grade: Grade) -> Field {
        let plan = joint_bounds(joint).map_or(1.0, |bounds| bounds.width().max(bounds.height()));
        let stack: f64 = joint.bodies.iter().map(|body| body.thickness).sum();
        let extent = if stack.is_finite() {
            plan.max(stack)
        } else {
            plan
        };
        let zone = |bolt: &bjc_core::pattern::Bolt| {
            let kind = joint.fasteners.get(bolt.fastener);
            let head = kind.map_or(0.0, |kind| kind.head_diameter);
            let nut = kind.map_or(0.0, |kind| kind.nut.bearing_diameter);
            let sink = kind
                .and_then(|kind| kind.counterbore)
                .map_or(0.0, |bore| bore.diameter);
            Zone {
                center: [bolt.x, bolt.z],
                reach: head.max(nut).max(sink).max(bolt.diameter) / 2.0,
                diameter: bolt.diameter,
            }
        };
        let layers = stack_layers(joint);
        let span = match (layers.first(), layers.last()) {
            (Some(first), Some(last)) => [first[0], last[1]],
            _ => [0.0, 0.0],
        };
        let groove = |(body, span): (&bjc_core::model::Body, &[f64; 2])| {
            let groove = body.groove?;
            let size = GROOVE_SHARE * groove.width.min(groove.depth);
            let height = [span[1] - groove.depth, span[1]];
            let radii = [groove.inner(), groove.outer()];
            Some(([body.x, body.z], radii, height, size))
        };
        let mut grooves: Vec<_> = joint
            .bodies
            .iter()
            .zip(&layers)
            .filter_map(groove)
            .collect();
        grooves.extend(cone_patches(joint));
        if grade.bearing {
            grooves.extend(crate::tet::bearing::bearing_patches(joint));
        }
        let layers = layers
            .iter()
            .zip(&joint.bodies)
            .map(|(layer, body)| (*layer, grade.depth * body.thickness))
            .collect();
        Field {
            grade,
            cap: grade.share * extent,
            zones: joint.bolts().iter().map(zone).collect(),
            span,
            layers,
            grooves,
            webs: Vec::new(),
        }
    }

    /// Edge length the zone wishes at the point [x, y, z].
    pub fn wish(&self, zone: &Zone, point: [f64; 3]) -> f64 {
        let across = (distance(zone.center, [point[0], point[2]]) - zone.reach).max(0.0);
        let along = (self.span[0] - point[1])
            .max(point[1] - self.span[1])
            .max(0.0);
        let away = across.hypot(along);
        let near = self.grade.low * zone.diameter + self.grade.growth * away;
        near.min(self.grade.high * zone.diameter)
    }

    /// Largest edge length at the height: that of the bodies there, or of
    /// the nearest body beyond the stack. Within the stack the bound of a
    /// thinner body reaches into its neighbours, growing by `SLOPE` per
    /// length, so that a wall rising from the face of a thin body starts
    /// with the edge length of that face.
    pub fn layer_cap(&self, y: f64) -> f64 {
        let gap = |span: &[f64; 2]| (span[0] - y).max(y - span[1]).max(0.0);
        let nearest = self
            .layers
            .iter()
            .map(|(span, _)| gap(span))
            .fold(f64::MAX, f64::min);
        let within = nearest <= 1e-9;
        self.layers
            .iter()
            .filter(|(span, _)| within || gap(span) <= nearest + 1e-9)
            .map(|(span, cap)| cap + SLOPE * gap(span))
            .fold(self.cap, f64::min)
    }

    /// Edge length at the point [x, y, z].
    pub fn size_at(&self, point: [f64; 3]) -> f64 {
        let wishes = self.zones.iter().map(|zone| self.wish(zone, point));
        let near = |(center, radii, height, size): &(Point, [f64; 2], [f64; 2], f64)| {
            let across = apart(*center, *radii, [point[0], point[2]]);
            let along = (height[0] - point[1]).max(point[1] - height[1]).max(0.0);
            size + self.grade.growth * across.hypot(along)
        };
        let grooves = self.grooves.iter().map(near);
        let webs = self
            .webs
            .iter()
            .map(|web| web.wish(self.grade.growth, point));
        wishes
            .chain(grooves)
            .chain(webs)
            .fold(self.layer_cap(point[1]), f64::min)
    }

    /// Edge length at the plan point within the height of the stack.
    pub fn size(&self, point: Point) -> f64 {
        self.size_at([point[0], self.span[0], point[1]])
    }

    /// Smallest edge length anywhere.
    pub fn smallest(&self) -> f64 {
        let low = self.zones.iter().map(|zone| self.grade.low * zone.diameter);
        let grooves = self.grooves.iter().map(|groove| groove.3);
        let webs = self.webs.iter().map(|web| web.size);
        low.chain(grooves).chain(webs).fold(self.cap, f64::min)
    }

    /// Largest edge length anywhere.
    pub fn largest(&self) -> f64 {
        if self.zones.is_empty() {
            return self.cap;
        }
        let high = self
            .zones
            .iter()
            .map(|zone| self.grade.high * zone.diameter);
        high.fold(0.0, f64::max).min(self.cap)
    }
}

impl tet_mesher::SizeField for Field {
    fn size_at(&self, point: [f64; 3]) -> f64 {
        Field::size_at(self, point)
    }

    fn smallest(&self) -> f64 {
        Field::smallest(self)
    }

    fn largest(&self) -> f64 {
        Field::largest(self)
    }
}
