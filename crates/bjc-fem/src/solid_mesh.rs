// BoltJointCheck - crates/bjc-fem/src/solid_mesh.rs
// Structured ten-node tetrahedra of a solid bolt, cut in two at the preload section.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The plan of the bolt is a disc in polar order: the centre, then one
//! ring of points per radius of the outline, all on the same spokes. Fans
//! around the centre and two triangles per cell between rings make the
//! plan triangles. Each layer between two node levels fills the triangles
//! within its radius with prisms, and every prism becomes three
//! tetrahedra. The split of a prism follows the rank of its plan points,
//! the same rule in every prism, so neighbouring faces match.
//!
//! The cells between two rings take their diagonals in turn, one from the
//! inner point of their first spoke and the next from the inner point of
//! their second spoke, and the rank of a point is its ring and whether its
//! spoke is even or odd. With an even count the mesh is thus mirror
//! symmetric to the plane through the axis and any spoke and repeats after
//! two cells around, so an axial force bends it in no direction. The first
//! spoke points along `turn`; bolts that lie symmetric in the joint and get
//! their turn from their place see the same mesh in their own frame.
//!
//! Mid-side nodes lie at the polar middle of their two corners: on the
//! circle for an edge along a ring, so the bolt has round sections even
//! with few elements around. At the level of the preload cut every node
//! below the cut has a twin above it; the two halves of the shank meet
//! there only through the cut pairs.

use fem_contact::element::EDGES;
use std::collections::HashMap;
use std::f64::consts::PI;

use crate::solid_shape::Shape;

/// Nodes and elements of one solid bolt with its own numbering.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SolidMesh {
    pub nodes: Vec<[f64; 3]>,
    pub elements: Vec<[usize; 10]>,
    /// Layer of every element; layer i lies between levels i and i + 1.
    pub layers: Vec<usize>,
    /// Node below the cut and its twin above it.
    pub cut: Vec<[usize; 2]>,
}

struct Builder<'a> {
    shape: &'a Shape,
    mesh: SolidMesh,
    /// Radius, angle and height of every node.
    polar: Vec<[f64; 3]>,
    corners: HashMap<(usize, usize), usize>,
    mids: HashMap<(usize, usize), usize>,
    /// Plan point of a corner node.
    plan: Vec<Option<usize>>,
}

impl Builder<'_> {
    /// Radius and angle of a plan point: 0 is the centre, then the rings.
    fn place(&self, point: usize) -> [f64; 2] {
        if point == 0 {
            return [0.0, 0.0];
        }
        let count = self.shape.divisions;
        let ring = (point - 1) / count;
        let spoke = (point - 1) % count;
        [
            self.shape.radii[ring],
            self.shape.turn + 2.0 * PI * spoke as f64 / count as f64,
        ]
    }

    fn add(&mut self, polar: [f64; 3]) -> usize {
        let [radius, angle, height] = polar;
        // A countersunk head moves its outer rings onto the cone.
        let radius = self
            .shape
            .cone
            .map_or(radius, |cone| cone.mapped(radius, height));
        let [x, z] = self.shape.axis;
        let node = [x + radius * angle.cos(), height, z + radius * angle.sin()];
        self.mesh.nodes.push(node);
        self.polar.push(polar);
        self.mesh.nodes.len() - 1
    }

    /// Corner node of a plan point in a slot: a level, or the twin below
    /// the cut as the slot after the last level.
    fn corner(&mut self, slot: usize, point: usize) -> usize {
        if let Some(node) = self.corners.get(&(slot, point)) {
            return *node;
        }
        let levels = &self.shape.levels;
        let height = levels.get(slot).copied().unwrap_or(levels[self.shape.cut]);
        let [radius, angle] = self.place(point);
        let node = self.add([radius, angle, height]);
        self.plan.push(Some(point));
        self.corners.insert((slot, point), node);
        node
    }

    fn mid(&mut self, a: usize, b: usize) -> usize {
        let key = (a.min(b), a.max(b));
        if let Some(node) = self.mids.get(&key) {
            return *node;
        }
        let [ra, ta, ya] = self.polar[a];
        let [rb, tb, yb] = self.polar[b];
        let polar = if ra == 0.0 {
            [rb / 2.0, tb, (ya + yb) / 2.0]
        } else if rb == 0.0 {
            [ra / 2.0, ta, (ya + yb) / 2.0]
        } else {
            // The shorter way round between the two angles.
            let turn = (tb - ta + PI).rem_euclid(2.0 * PI) - PI;
            [(ra + rb) / 2.0, ta + turn / 2.0, (ya + yb) / 2.0]
        };
        let node = self.add(polar);
        self.plan.push(None);
        self.mids.insert(key, node);
        node
    }

    /// Appends a tetrahedron of four corners with positive volume.
    fn tetrahedron(&mut self, mut corners: [usize; 4], layer: usize) {
        let p = |node: usize| self.mesh.nodes[node];
        let [a, b, c, d] = corners.map(p);
        let u = [0, 1, 2].map(|axis| b[axis] - a[axis]);
        let v = [0, 1, 2].map(|axis| c[axis] - a[axis]);
        let w = [0, 1, 2].map(|axis| d[axis] - a[axis]);
        let volume = u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0])
            + u[2] * (v[0] * w[1] - v[1] * w[0]);
        if volume < 0.0 {
            corners.swap(1, 2);
        }
        let mut element = [0; 10];
        element[..4].copy_from_slice(&corners);
        for (index, (first, second)) in EDGES.iter().enumerate() {
            element[4 + index] = self.mid(corners[*first], corners[*second]);
        }
        self.mesh.elements.push(element);
        self.mesh.layers.push(layer);
    }
}

/// Plan triangles with the number of rings each needs. A cell of an even
/// spoke takes the diagonal from its first spoke outwards to the next one,
/// a cell of an odd spoke the mirrored diagonal.
fn triangles(rings: usize, count: usize) -> Vec<([usize; 3], usize)> {
    let point = |ring: usize, spoke: usize| 1 + (ring - 1) * count + spoke % count;
    let mut found = Vec::new();
    for spoke in 0..count {
        found.push(([0, point(1, spoke), point(1, spoke + 1)], 1));
        let mirrored = spoke % 2 == 1;
        for ring in 1..rings {
            let quad = [
                point(ring, spoke),
                point(ring + 1, spoke),
                point(ring + 1, spoke + 1),
                point(ring, spoke + 1),
            ];
            let halves = if mirrored {
                [[quad[0], quad[1], quad[3]], [quad[1], quad[2], quad[3]]]
            } else {
                [[quad[0], quad[1], quad[2]], [quad[0], quad[2], quad[3]]]
            };
            for half in halves {
                found.push((half, ring + 1));
            }
        }
    }
    found
}

/// Order of the plan points in the split of a prism: the centre first,
/// then by ring and by the parity of the spoke. Neighbours on a ring
/// differ in parity, so the number of the point decides only where an odd
/// count closes the ring.
fn rank(point: usize, count: usize) -> (usize, usize, usize) {
    if point == 0 {
        return (0, 0, 0);
    }
    let ring = 1 + (point - 1) / count;
    let spoke = (point - 1) % count;
    (ring, spoke % 2, point)
}

/// The mesh of the bolt with the outline `shape`.
pub fn solid_mesh(shape: &Shape) -> SolidMesh {
    let mut builder = Builder {
        shape,
        mesh: SolidMesh::default(),
        polar: Vec::new(),
        corners: HashMap::new(),
        mids: HashMap::new(),
        plan: Vec::new(),
    };
    let twin = shape.levels.len();
    let plan = triangles(shape.radii.len(), shape.divisions);
    for (layer, reach) in shape.reach.iter().enumerate() {
        let top = if layer + 1 == shape.cut {
            twin
        } else {
            layer + 1
        };
        let within = |rings: &usize| *rings > shape.start && rings <= reach;
        for (points, _) in plan.iter().filter(|(_, rings)| within(rings)) {
            let mut sorted = *points;
            sorted.sort_unstable_by_key(|point| rank(*point, shape.divisions));
            let [a, b, c] = sorted.map(|point| builder.corner(layer, point));
            let [d, e, f] = sorted.map(|point| builder.corner(top, point));
            builder.tetrahedron([a, b, c, d], layer);
            builder.tetrahedron([b, c, d, e], layer);
            builder.tetrahedron([c, d, e, f], layer);
        }
    }
    let upper = |builder: &Builder, node: usize| {
        let point = builder.plan[node]?;
        builder.corners.get(&(shape.cut, point)).copied()
    };
    let mut cut = Vec::new();
    for (&(slot, _), &node) in &builder.corners {
        if slot == twin {
            if let Some(above) = upper(&builder, node) {
                cut.push([node, above]);
            }
        }
    }
    let lower: HashMap<usize, usize> = cut.iter().map(|[low, high]| (*low, *high)).collect();
    for (&(a, b), &node) in &builder.mids {
        if let (Some(high_a), Some(high_b)) = (lower.get(&a), lower.get(&b)) {
            let key = (*high_a.min(high_b), *high_a.max(high_b));
            if let Some(above) = builder.mids.get(&key) {
                cut.push([node, *above]);
            }
        }
    }
    cut.sort_unstable();
    builder.mesh.cut = cut;
    builder.mesh
}
