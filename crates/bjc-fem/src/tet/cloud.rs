// BoltJointCheck - crates/bjc-fem/src/tet/cloud.rs
// Graded constrained Delaunay triangulation of a flat domain.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The domain is given by constrained polylines whose points are already
//! spaced by the size field. A staggered grid at the largest length seeds
//! the inside; size passes then insert the circumcentre of every triangle
//! whose longest edge exceeds `OVERSIZE` times the local length, and a
//! Ruppert refinement (Shewchuk's terminating variant in spade) lifts the
//! smallest angles. Constrained edges are never split, so the boundary
//! keeps exactly the given points. A point is inserted only where no point
//! lies closer than a share of the local length; a plain Delaunay copy of
//! the points answers these nearest neighbour queries.

use spade::handles::FixedVertexHandle;
use spade::{
    AngleLimit, ConstrainedDelaunayTriangulation, DelaunayTriangulation, Point2,
    RefinementParameters, Triangulation,
};

use crate::finding::Finding;
use crate::outline::{distance, Point};
use crate::tet::volume::{too_many, POINT_LIMIT};

/// Grid seeds keep at least this share of the local length to every point.
const SPACING: f64 = 0.6;
/// Points of the size passes keep at least this share.
const SPLIT_SPACING: f64 = 0.5;
/// A triangle whose longest edge exceeds this multiple of the local length
/// gets its circumcentre.
const OVERSIZE: f64 = 1.3;
/// Size passes, at most.
const PASSES: usize = 12;
/// Rows and columns of the seed grid, at most.
const GRID: usize = 4000;
/// Smallest angle the refinement aims for, in degrees.
pub const ANGLE: f64 = 25.0;
/// Points the refinement may add, at most.
const BUDGET: usize = POINT_LIMIT;

#[derive(Default)]
pub struct Cloud {
    cdt: ConstrainedDelaunayTriangulation<Point2<f64>>,
    index: DelaunayTriangulation<Point2<f64>>,
}

fn circumcenter(corners: [Point; 3]) -> Option<Point> {
    let [a, b, c] = corners;
    let (bx, by, cx, cy) = (b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]);
    let twice = 2.0 * (bx * cy - by * cx);
    if twice.abs() < f64::EPSILON {
        return None;
    }
    let (lb, lc) = (bx * bx + by * by, cx * cx + cy * cy);
    Some([
        a[0] + (cy * lb - by * lc) / twice,
        a[1] + (bx * lc - cx * lb) / twice,
    ])
}

impl Cloud {
    pub fn insert(&mut self, point: Point) -> Result<FixedVertexHandle, Finding> {
        let count = self.cdt.num_vertices();
        if count >= POINT_LIMIT {
            return Err(too_many(count));
        }
        let position = Point2::new(point[0], point[1]);
        self.index
            .insert(position)
            .map_err(|_| Finding::Triangulation)?;
        self.cdt
            .insert(position)
            .map_err(|_| Finding::Triangulation)
    }

    fn nearest(&self, point: Point) -> f64 {
        let probe = Point2::new(point[0], point[1]);
        self.index
            .nearest_neighbor(probe)
            .map_or(f64::MAX, |vertex| {
                let at = vertex.position();
                distance([at.x, at.y], point)
            })
    }

    /// Inserts the points and constrains the edges between them; the
    /// handles in the order of the points.
    pub fn polyline(
        &mut self,
        points: &[Point],
        closed: bool,
    ) -> Result<Vec<FixedVertexHandle>, Finding> {
        let mut handles = Vec::with_capacity(points.len());
        for point in points {
            handles.push(self.insert(*point)?);
        }
        let ends = if closed {
            handles.len()
        } else {
            handles.len().saturating_sub(1)
        };
        for at in 0..ends {
            let (from, to) = (handles[at], handles[(at + 1) % handles.len()]);
            if from != to {
                self.cdt
                    .add_constraint_and_split(from, to, |position| position);
            }
        }
        Ok(handles)
    }

    fn offer(&mut self, point: Point, size: f64, share: f64) -> Result<bool, Finding> {
        if self.nearest(point) < share * size {
            return Ok(false);
        }
        self.insert(point)?;
        Ok(true)
    }

    /// Seeds the inside and refines it to the size field. `phase`, a share
    /// of the step, shifts the seed grid, so that planes at other heights
    /// do not repeat the same points straight above each other: four such
    /// points lie in one plane and give tetrahedra without volume.
    pub fn grade(
        &mut self,
        size: &dyn Fn(Point) -> f64,
        inside: &dyn Fn(Point) -> bool,
        step: f64,
        phase: f64,
    ) -> Result<(), Finding> {
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for vertex in self.cdt.vertices() {
            let at = vertex.position();
            low = [low[0].min(at.x), low[1].min(at.y)];
            high = [high[0].max(at.x), high[1].max(at.y)];
        }
        let columns = (((high[0] - low[0]) / step).ceil() as usize).min(GRID);
        let rows = (((high[1] - low[1]) / (0.866 * step)).ceil() as usize).min(GRID);
        for row in 0..=rows {
            let shift = if row % 2 == 0 {
                0.25 * step
            } else {
                0.75 * step
            };
            for column in 0..=columns {
                let point = [
                    low[0] + (column as f64 + phase) * step + shift,
                    low[1] + (row as f64 + 0.5 + phase) * 0.866 * step,
                ];
                if inside(point) {
                    self.offer(point, size(point), SPACING)?;
                }
            }
        }
        for _ in 0..PASSES {
            let mut wanted = Vec::new();
            for face in self.cdt.inner_faces() {
                let corners = face
                    .vertices()
                    .map(|vertex| [vertex.position().x, vertex.position().y]);
                let center =
                    [0, 1].map(|axis| corners.iter().map(|corner| corner[axis]).sum::<f64>() / 3.0);
                let longest = (0..3)
                    .map(|at| distance(corners[at], corners[(at + 1) % 3]))
                    .fold(0.0, f64::max);
                if inside(center) && longest > OVERSIZE * size(center) {
                    let split = circumcenter(corners).filter(|point| inside(*point));
                    wanted.push(split.unwrap_or(center));
                }
            }
            let mut added = 0;
            for point in wanted {
                added += usize::from(self.offer(point, size(point), SPLIT_SPACING)?);
            }
            if added == 0 {
                break;
            }
        }
        Ok(())
    }

    /// Lifts the smallest angles without splitting triangles below the
    /// area `floor` squared; points, counterclockwise triangles and the
    /// constrained edges.
    pub fn finish(mut self, floor: f64) -> Result<Mesh2, Finding> {
        let parameters = RefinementParameters::<f64>::new()
            .keep_constraint_edges()
            .with_angle_limit(AngleLimit::from_deg(ANGLE))
            .with_min_required_area(floor * floor)
            .with_max_additional_vertices(BUDGET);
        if !self.cdt.refine(parameters).refinement_complete {
            return Err(Finding::Refinement);
        }
        let points = self
            .cdt
            .vertices()
            .map(|vertex| [vertex.position().x, vertex.position().y])
            .collect();
        let triangles = self
            .cdt
            .inner_faces()
            .map(|face| face.vertices().map(|vertex| vertex.index()))
            .collect();
        let constrained = self
            .cdt
            .undirected_edges()
            .filter(|edge| edge.is_constraint_edge())
            .map(|edge| {
                let [one, two] = edge.vertices().map(|vertex| vertex.index());
                [one.min(two), one.max(two)]
            })
            .collect();
        Ok(Mesh2 {
            points,
            triangles,
            constrained,
        })
    }
}

/// A finished flat triangulation.
pub struct Mesh2 {
    pub points: Vec<Point>,
    pub triangles: Vec<[usize; 3]>,
    /// Constrained edges, smaller vertex first.
    pub constrained: Vec<[usize; 2]>,
}
