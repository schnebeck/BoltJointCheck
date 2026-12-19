// BoltJointCheck - crates/bjc-fem/src/plan.rs
// One triangulation of the plan for the whole stack, shared by all bodies.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use spade::{
    AngleLimit, ConstrainedDelaunayTriangulation, Point2, RefinementParameters, Triangulation,
};

use crate::finding::Finding;
use crate::frame::Frame;
use crate::outline::Point;
use crate::settings::MeshSettings;

/// Triangulation of the plan. A triangle lists its corners counter-clockwise
/// in the plan (first axis x, second axis z).
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub points: Vec<Point>,
    pub triangles: Vec<[usize; 3]>,
    /// For every body the triangles that lie in its outline and outside its
    /// holes, ascending.
    pub members: Vec<Vec<usize>>,
    /// For every body the triangles of its members under its adjoining
    /// structure, ascending; empty without one.
    pub adjoining: Vec<Vec<usize>>,
}

impl Plan {
    pub fn centroid(&self, triangle: usize) -> Point {
        let [a, b, c] = self.triangles[triangle].map(|corner| self.points[corner]);
        [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0]
    }

    pub fn area(&self, triangle: usize) -> f64 {
        let [a, b, c] = self.triangles[triangle].map(|corner| self.points[corner]);
        ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])) / 2.0
    }
}

type Mesh2 = ConstrainedDelaunayTriangulation<Point2<f64>>;

/// Adds a closed loop as constraint edges. Edges that cross loops already
/// present are split at the crossings.
fn add_loop(mesh: &mut Mesh2, points: &[Point]) -> Result<(), Finding> {
    let mut handles = Vec::with_capacity(points.len());
    for point in points {
        let handle = mesh.insert(Point2::new(point[0], point[1]));
        handles.push(handle.map_err(|_| Finding::Triangulation)?);
    }
    for index in 0..handles.len() {
        let from = handles[index];
        let to = handles[(index + 1) % handles.len()];
        if from != to {
            mesh.add_constraint_and_split(from, to, |position| position);
        }
    }
    Ok(())
}

fn all_loops(frame: &Frame) -> Vec<&[Point]> {
    let mut loops: Vec<&[Point]> = Vec::new();
    for region in &frame.regions {
        loops.push(&region.outer);
        if let Some(bore) = &region.bore {
            loops.push(&bore.points);
        }
        if let Some(part) = &region.adjoining {
            loops.push(&part.outer);
            if let Some(inner) = &part.inner {
                loops.push(inner);
            }
        }
    }
    for bolt in &frame.bolts {
        loops.push(&bolt.hole.points);
        loops.push(&bolt.head.points);
        if let Some(chamfer) = &bolt.chamfer {
            loops.push(&chamfer.points);
        }
        if let Some(nut) = &bolt.nut {
            loops.push(&nut.points);
        }
        if let Some((bore, _)) = &bolt.counterbore {
            loops.push(&bore.points);
        }
    }
    loops
}

/// Whether every edge of the convex hull is an edge of a loop. Otherwise
/// the hull closes notches of the outlines with edges of its own, and the
/// refinement meets flat wedges there that it splits without an end.
fn hull_is_outline(mesh: &Mesh2) -> bool {
    mesh.convex_hull()
        .all(|edge| mesh.is_constraint_edge(edge.as_undirected().fix()))
}

/// Rectangle around all loops at the distance `margin`. With it the hull
/// lies away from the outlines and the notches fill with ordinary triangles.
fn surround(frame: &Frame, margin: f64) -> Vec<Point> {
    let mut low = [f64::MAX, f64::MAX];
    let mut high = [f64::MIN, f64::MIN];
    for point in all_loops(frame).into_iter().flatten() {
        for axis in 0..2 {
            low[axis] = low[axis].min(point[axis] - margin);
            high[axis] = high[axis].max(point[axis] + margin);
        }
    }
    vec![low, [high[0], low[1]], high, [low[0], high[1]]]
}

/// Whether the point belongs to the body: inside the outline, outside the
/// bore and outside the holes of its bolts.
fn in_body(frame: &Frame, body: usize, point: Point) -> bool {
    let region = &frame.regions[body];
    let drilled = |bolt: &usize| frame.bolts[*bolt].hole.contains(point);
    region.contains(point) && !region.bolts.iter().any(drilled)
}

/// Triangulates the plan and refines it to the edge length of the settings.
/// `vertex_budget` bounds the points the refinement may add.
pub fn triangulate(
    frame: &Frame,
    settings: &MeshSettings,
    vertex_budget: usize,
) -> Result<Plan, Finding> {
    let mut mesh = Mesh2::new();
    for points in all_loops(frame) {
        add_loop(&mut mesh, points)?;
    }
    if !hull_is_outline(&mesh) {
        add_loop(&mut mesh, &surround(frame, 2.0 * settings.size))?;
    }
    let smallest = frame
        .bolts
        .iter()
        .map(|bolt| bolt.hole.radius)
        .fold(settings.size, f64::min);
    // Triangles at joined loops are as small as half the reach of the loop.
    let joined = frame.finest.map_or(f64::MAX, |reach| reach / 10.0);
    let floor = (smallest / 40.0).min(joined).powi(2);
    let parameters = RefinementParameters::<f64>::new()
        .with_angle_limit(AngleLimit::from_deg(settings.angle))
        .with_max_allowed_area(3.0_f64.sqrt() / 4.0 * settings.size * settings.size)
        .with_min_required_area(floor)
        .with_max_additional_vertices(vertex_budget);
    let outcome = mesh.refine(parameters);
    if !outcome.refinement_complete {
        return Err(Finding::Refinement);
    }
    let points: Vec<Point> = mesh
        .vertices()
        .map(|vertex| [vertex.position().x, vertex.position().y])
        .collect();
    let corners = |face: spade::handles::FaceHandle<spade::handles::InnerTag, _, _, _, _>| {
        face.vertices().map(|vertex| vertex.index())
    };
    let triangles: Vec<[usize; 3]> = mesh.inner_faces().map(corners).collect();
    let mut plan = Plan {
        points,
        triangles,
        members: Vec::new(),
        adjoining: Vec::new(),
    };
    for (body, region) in frame.regions.iter().enumerate() {
        let inside = |triangle: &usize| in_body(frame, body, plan.centroid(*triangle));
        let members: Vec<usize> = (0..plan.triangles.len()).filter(inside).collect();
        let carried = |triangle: &&usize| {
            let center = plan.centroid(**triangle);
            region
                .adjoining
                .as_ref()
                .is_some_and(|part| part.contains(center))
        };
        plan.adjoining
            .push(members.iter().filter(carried).copied().collect());
        plan.members.push(members);
    }
    Ok(plan)
}
