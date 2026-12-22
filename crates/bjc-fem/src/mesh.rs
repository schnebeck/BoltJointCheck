// BoltJointCheck - crates/bjc-fem/src/mesh.rs
// The mesh of a stack: nodes, ten-node tetrahedra and the node sets of the joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::frame::Frame;
use crate::plan::Plan;

/// Marks a corner of the plan that a body does not use at a level.
pub const ABSENT: u32 = u32::MAX;

/// Elements of one body. The body is a pile of layers over its plan
/// triangles; inside a counterbore the pile ends at the floor.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyMesh {
    /// Heights of the node levels, ascending; one more than layers.
    pub levels: Vec<f64>,
    /// Corner node of every plan point at every level, `ABSENT` where the
    /// body has none. Index: level times number of plan points plus point.
    pub corners: Vec<u32>,
    /// Number of layers above every plan triangle; zero outside the body.
    pub piles: Vec<u16>,
    /// Nodes and elements of the body including its adjoining structure.
    pub nodes: Range<usize>,
    pub elements: Range<usize>,
    pub adjoining: Option<AdjoiningMesh>,
}

/// Layers of an adjoining structure. It shares the corner and mid-side
/// nodes of its body in the plane where it stands on the body.
#[derive(Debug, Clone, PartialEq)]
pub struct AdjoiningMesh {
    /// Heights of the node levels, ascending.
    pub levels: Vec<f64>,
    /// Corner node of every plan point at every level, as in `BodyMesh`.
    pub corners: Vec<u32>,
    /// Plan triangles under the structure, ascending.
    pub triangles: Vec<usize>,
    /// Whether it stands below the first body.
    pub below: bool,
}

impl AdjoiningMesh {
    /// Level of the free end.
    pub fn end(&self) -> usize {
        if self.below {
            0
        } else {
            self.levels.len() - 1
        }
    }
}

/// Coincident nodes of two bodies at their common plane.
#[derive(Debug, Clone, PartialEq)]
pub struct Interface {
    pub lower: usize,
    pub upper: usize,
    /// Node of the lower body and node of the upper body at the same place.
    pub pairs: Vec<[usize; 2]>,
    /// Plan triangles that both bodies cover.
    pub triangles: Vec<usize>,
}

/// Node sets of one bolt.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoltSets {
    /// Bearing ring under the head on the last body or on the counterbore floor.
    pub head: Vec<usize>,
    /// Plan triangles of the head bearing ring.
    pub head_triangles: Vec<usize>,
    /// Plan triangles of the bearing ring of the nut; empty without a nut.
    pub nut_triangles: Vec<usize>,
    /// Bearing ring of the nut under the first body; empty without a nut.
    pub nut: Vec<usize>,
    /// Hole wall of the first body along the engaged thread; empty with a nut.
    pub thread: Vec<usize>,
    /// Hole wall in every body the bolt passes; empty for the others.
    pub walls: Vec<Vec<usize>>,
}

/// Node sets of the free faces of one body. Bottom and top leave out the
/// area under an adjoining structure; its free end and its lateral
/// surfaces have sets of their own, empty without a structure.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BodyFaces {
    pub bottom: Vec<usize>,
    pub top: Vec<usize>,
    pub outer: Vec<usize>,
    pub bore: Vec<usize>,
    pub end: Vec<usize>,
    pub adjoining_outer: Vec<usize>,
    pub adjoining_inner: Vec<usize>,
}

/// A bearing ring whose meshed area differs from the ring of the input: an
/// edge of its body or a neighbouring bolt cuts it, or it follows a loop
/// next to it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CutRing {
    pub bolt: usize,
    /// The ring of the nut; otherwise the ring under the head.
    pub nut: bool,
    /// Meshed area of the ring divided by the area of the whole ring.
    pub share: f64,
}

/// Numbers that describe the mesh and the result of its check.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MeshReport {
    pub nodes: usize,
    pub elements: usize,
    pub plan_triangles: usize,
    /// Smallest angle of the plan triangles in use, in degrees.
    pub plan_angle: f64,
    /// Largest ratio of longest edge to smallest height of an element.
    pub aspect: f64,
    /// Per body the relative difference between meshed volume and the volume
    /// with true circles. The polygons have the area of their circles, so
    /// only rounding is left.
    pub circle_effect: Vec<f64>,
    /// Bearing rings whose meshed area differs from the ring of the input.
    pub cut: Vec<CutRing>,
    /// Largest distance by which an outline, a bore, a hole or a counterbore
    /// was moved onto a loop it ran close to or away from it.
    pub welded: f64,
    /// Whether coarser settings were used to stay within the limits.
    pub coarsened: bool,
    /// The bearing rings of head and nut are meshed with the edges of the
    /// grade, since the mesh does not close with finer ones.
    pub plain_rings: bool,
    /// The node ceiling of the level if the mesh stays above it.
    pub above: Option<usize>,
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    /// Coordinates x, y, z; y runs along the bolt axis.
    pub nodes: Vec<[f64; 3]>,
    /// Corners 0 to 3, then the mid-side nodes of the edges 0-1, 1-2, 2-0,
    /// 0-3, 1-3, 2-3.
    pub elements: Vec<[usize; 10]>,
    pub bodies: Vec<BodyMesh>,
    /// Mid-side node of two corner nodes, keyed with the smaller one first.
    pub mids: HashMap<(usize, usize), usize>,
    pub plan: Plan,
    pub frame: Frame,
    pub interfaces: Vec<Interface>,
    pub bolts: Vec<BoltSets>,
    pub faces: Vec<BodyFaces>,
    pub report: MeshReport,
}

impl Mesh {
    pub fn corner(&self, body: usize, point: usize, level: usize) -> Option<usize> {
        let index = level * self.plan.points.len() + point;
        let node = *self.bodies.get(body)?.corners.get(index)?;
        (node != ABSENT).then_some(node as usize)
    }

    /// Corner node of the adjoining structure of the body.
    pub fn adjoining_corner(&self, body: usize, point: usize, level: usize) -> Option<usize> {
        let part = self.bodies.get(body)?.adjoining.as_ref()?;
        let node = *part.corners.get(level * self.plan.points.len() + point)?;
        (node != ABSENT).then_some(node as usize)
    }

    pub fn mid(&self, first: usize, second: usize) -> Option<usize> {
        self.mids
            .get(&(first.min(second), first.max(second)))
            .copied()
    }

    /// The six nodes of a plan triangle at one level of a body: three
    /// corners, then the mid-side nodes of the edges 0-1, 1-2, 2-0.
    pub fn face(&self, body: usize, triangle: usize, level: usize) -> Option<[usize; 6]> {
        let [a, b, c] = self.plan.triangles[triangle];
        let a = self.corner(body, a, level)?;
        let b = self.corner(body, b, level)?;
        let c = self.corner(body, c, level)?;
        Some([a, b, c, self.mid(a, b)?, self.mid(b, c)?, self.mid(c, a)?])
    }

    /// Body that owns the element.
    pub fn element_body(&self, element: usize) -> Option<usize> {
        self.bodies
            .iter()
            .position(|body| body.elements.contains(&element))
    }

    /// Level of a body at which the pile over the triangle ends.
    pub fn pile(&self, body: usize, triangle: usize) -> usize {
        self.bodies[body].piles[triangle] as usize
    }
}
