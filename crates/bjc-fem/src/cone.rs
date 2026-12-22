// BoltJointCheck - crates/bjc-fem/src/cone.rs
// Fits the mesh around the hole of a countersunk head to the cone of its countersink.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The extruding mesher meshes the uppermost body with the plain hole and
//! with node levels through the body at the depths of the outer and the
//! inner edge of the bearing ring and of the bottom of the cone.
//! Afterwards the nodes around the hole move radially, so that the hole
//! wall above the bottom of the cone becomes the cone.
//!
//! Within the zone of the bolt the plan distance r of a node at the depth
//! s grows by k (c(s) - r_h) w(r): c(s) is the radius of the cone, r_h the
//! radius of the hole and w falls linearly from one at the corners of the
//! hole to zero at the edge of the zone. The factor k is the ratio of the
//! corner radius to the radius of the hole polygon, which keeps the area
//! of every polygon at the area of its circle. The mapping is continuous
//! and grows with r while the push stays below the width of the zone, so
//! no element turns over. Nodes on the top face stay in it, nodes below
//! the cone and outside the zone keep their place, and quadratic elements
//! take the curved form of the mapping.

use bjc_core::countersunk::Cone;
use bjc_core::geometry::stack_layers;
use bjc_core::model::Joint;

use crate::finding::Finding;
use crate::frame::Frame;
use crate::imported_sets::{boundary, faces_on};
use crate::mesh::Mesh;
use crate::outline::Point;

/// Distance in mm within which a node lies on a level.
const TOLERANCE: f64 = 1e-4;
/// Share of the hole radius within which a node lies on the cone.
const BAND: f64 = 0.15;
/// Smallest slope of the mapping along the radius.
const SLOPE: f64 = 0.2;

/// Heights of the node levels that the countersinks need in the uppermost
/// body: outer and inner edge of the bearing ring and bottom of the cone.
pub fn heights(joint: &Joint) -> Vec<f64> {
    let Some(top) = stack_layers(joint).last().map(|span| span[1]) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for index in joint.used_fasteners() {
        if let Some(cone) = joint.fasteners[index].cone() {
            found.extend(depths(&cone).into_iter().map(|depth| top - depth));
        }
    }
    found
}

/// Depths of the outer and inner edge of the bearing ring and of the
/// bottom of the cone; an inner edge on the hole lies at the bottom and
/// counts once.
fn depths(cone: &Cone) -> Vec<f64> {
    let [outer, inner] = cone.bearing_depths();
    let mut found = vec![outer, inner, cone.depth()];
    found.dedup_by(|a, b| (*a - *b).abs() <= TOLERANCE);
    found
}

/// The cone with its centre and the factor k of the hole polygon.
#[derive(Debug, Clone, Copy)]
pub struct Fitted {
    pub cone: Cone,
    pub center: Point,
    pub scale: f64,
}

impl Fitted {
    /// Radius that the hole wall reaches at the depth.
    fn wall(&self, depth: f64) -> f64 {
        let depth = depth.clamp(0.0, self.cone.depth());
        self.scale * self.cone.radius_at(depth)
    }

    /// New plan distance of a node at the distance `radius` and the depth.
    fn moved(&self, radius: f64, depth: f64) -> f64 {
        let hole = self.scale * self.cone.bottom;
        let push = self.wall(depth) - hole;
        let zone = self.cone.zone();
        let share = ((zone - radius) / (zone - hole)).clamp(0.0, 1.0);
        radius + push * share
    }

    /// Whether the mapping rises with the radius by `SLOPE` at least.
    fn monotonic(&self) -> bool {
        let hole = self.scale * self.cone.bottom;
        let push = self.wall(0.0) - hole;
        1.0 - push / (self.cone.zone() - hole) >= SLOPE
    }

    /// Whether the node lies on the cone between the top face and its bottom.
    pub fn touches(&self, node: [f64; 3], top: f64) -> bool {
        let depth = top - node[1];
        let within = depth >= -TOLERANCE && depth <= self.cone.depth() + TOLERANCE;
        within && self.on_wall(node, depth)
    }

    fn on_wall(&self, node: [f64; 3], depth: f64) -> bool {
        let radius = (node[0] - self.center[0]).hypot(node[2] - self.center[1]);
        (radius - self.wall(depth)).abs() <= BAND * self.cone.bottom
    }

    /// Whether the node lies on the cone between the edges of the bearing ring.
    pub fn bears(&self, node: [f64; 3], top: f64) -> bool {
        let depth = top - node[1];
        let [outer, inner] = self.cone.bearing_depths();
        let within = depth >= outer - TOLERANCE && depth <= inner + TOLERANCE;
        within && self.on_wall(node, depth)
    }
}

/// The cones of the bolts of the frame with the factor k of their hole
/// polygons.
pub fn fitted(frame: &Frame) -> Vec<Option<Fitted>> {
    let fit = |rings: &crate::frame::BoltRings| {
        rings.cone.map(|cone| Fitted {
            cone,
            center: rings.hole.center,
            scale: rings.hole.reach / rings.hole.radius,
        })
    };
    frame.bolts.iter().map(fit).collect()
}

/// Moves the nodes around the hole of every countersunk bolt onto the
/// mapping; `top` is the height of the surface of the uppermost body.
pub fn fit<'a>(
    nodes: impl Iterator<Item = &'a mut [f64; 3]>,
    cones: &[Option<Fitted>],
    top: f64,
) -> Result<(), Finding> {
    for (bolt, cone) in cones.iter().enumerate() {
        if cone.is_some_and(|cone| !cone.monotonic()) {
            return Err(Finding::BoltSize { bolt });
        }
    }
    let active: Vec<&Fitted> = cones.iter().flatten().collect();
    if active.is_empty() {
        return Ok(());
    }
    for node in nodes {
        let depth = top - node[1];
        for cone in &active {
            if depth < -TOLERANCE || depth > cone.cone.depth() {
                continue;
            }
            let along = [node[0] - cone.center[0], node[2] - cone.center[1]];
            let radius = along[0].hypot(along[1]);
            if radius >= cone.cone.zone() || radius <= 0.0 {
                continue;
            }
            let factor = cone.moved(radius, depth) / radius;
            node[0] = cone.center[0] + along[0] * factor;
            node[2] = cone.center[1] + along[1] * factor;
        }
    }
    Ok(())
}

/// Nodes of the boundary faces of the body on the cone whose centre lies
/// between the edges of the bearing ring. Where the mesh has no nodes along
/// an edge of the ring, since it runs close to the rim or to the bottom of
/// the cone, the faces reach on to that neighbour.
pub fn bearing_nodes(mesh: &Mesh, body: usize, cone: &Fitted, top: f64) -> Vec<usize> {
    let faces = boundary(mesh, body);
    let on = |node: [f64; 3]| cone.touches(node, top);
    faces_on(&faces, mesh, on, |centre| cone.bears(centre, top))
}
