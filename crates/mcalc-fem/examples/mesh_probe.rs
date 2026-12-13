// MCalc - crates/mcalc-fem/examples/mesh_probe.rs
// Mesh-only probe: node counts of the coarse level and of a plan graded by a
// size field around the bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Usage: mesh_probe <project.mcalc> <low> <high> <growth> <layer> <share>
//! Each bolt zone with the nominal diameter d asks for the size
//! min(high d, low d + growth s, share * extent), s the distance from its
//! bearing ring; the field takes the smallest wish of all zones. The layer
//! height is `layer` times the smallest d.

use std::path::PathBuf;

use mcalc_core::project::Project;
use mcalc_fem::extrude::extrude;
use mcalc_fem::frame::{frame, Frame};
use mcalc_fem::mesh::{Mesh, MeshReport};
use mcalc_fem::mesher::check;
use mcalc_fem::outline::{distance, Point};
use mcalc_fem::plan::Plan;
use mcalc_fem::sets::attach;
use mcalc_fem::settings::MeshSettings;
use mcalc_fem::{mesh_joint, Finding};
use spade::{
    AngleLimit, ConstrainedDelaunayTriangulation, Point2, RefinementParameters, Triangulation,
};

type Cdt = ConstrainedDelaunayTriangulation<Point2<f64>>;

struct Zone {
    center: Point,
    reach: f64,
    diameter: f64,
}

struct Field {
    low: f64,
    high: f64,
    growth: f64,
    cap: f64,
    zones: Vec<Zone>,
}

impl Field {
    fn wish(&self, zone: &Zone, point: Point) -> f64 {
        let away = (distance(zone.center, point) - zone.reach).max(0.0);
        (self.low * zone.diameter + self.growth * away).min(self.high * zone.diameter)
    }

    fn size(&self, point: Point) -> f64 {
        let wishes = self.zones.iter().map(|zone| self.wish(zone, point));
        wishes.fold(self.cap, f64::min)
    }

    fn smallest(&self) -> f64 {
        let low = self.zones.iter().map(|zone| self.low * zone.diameter);
        low.fold(self.cap, f64::min)
    }

    fn largest(&self) -> f64 {
        let high = self.zones.iter().map(|zone| self.high * zone.diameter);
        high.fold(0.0, f64::max).min(self.cap)
    }
}

fn loops(frame: &Frame) -> Vec<Vec<Point>> {
    let mut all = Vec::new();
    for region in &frame.regions {
        all.push(region.outer.clone());
        all.extend(region.bore.iter().map(|bore| bore.points.clone()));
        if let Some(part) = &region.adjoining {
            all.push(part.outer.clone());
            all.extend(part.inner.clone());
        }
    }
    for bolt in &frame.bolts {
        all.push(bolt.hole.points.clone());
        all.push(bolt.head.points.clone());
        all.extend(bolt.nut.iter().map(|nut| nut.points.clone()));
        all.extend(bolt.counterbore.iter().map(|sink| sink.0.points.clone()));
    }
    all
}

fn in_material(frame: &Frame, point: Point) -> bool {
    let drilled = frame.bolts.iter().any(|bolt| bolt.hole.contains(point));
    let carried = |region: &mcalc_fem::frame::Region| {
        region.contains(point)
            || region
                .adjoining
                .as_ref()
                .is_some_and(|part| part.contains(point))
    };
    !drilled && frame.regions.iter().any(carried)
}

/// Seeds on rings around every bolt and on a background grid, each kept only
/// where no seed or loop corner lies closer than 0.6 h.
fn seeds(frame: &Frame, field: &Field) -> Vec<Point> {
    let corners: Vec<Point> = loops(frame).into_iter().flatten().collect();
    let mut kept: Vec<Point> = Vec::new();
    let offer = |point: Point, kept: &mut Vec<Point>| {
        let gap = 0.6 * field.size(point);
        let free = |other: &Point| distance(*other, point) >= gap;
        if in_material(frame, point) && corners.iter().all(free) && kept.iter().all(free) {
            kept.push(point);
        }
    };
    for zone in &field.zones {
        let (center, reach) = (&zone.center, zone.reach);
        let mut radius = reach + field.low * zone.diameter;
        for _ in 0..200 {
            let size = field.wish(zone, [center[0] + radius, center[1]]);
            if size >= field.largest() {
                break;
            }
            let count = (2.0 * std::f64::consts::PI * radius / size).ceil() as usize;
            for step in 0..count {
                let angle = 2.0 * std::f64::consts::PI * step as f64 / count as f64;
                offer(
                    [
                        center[0] + radius * angle.cos(),
                        center[1] + radius * angle.sin(),
                    ],
                    &mut kept,
                );
            }
            radius += size;
        }
    }
    let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
    for point in &corners {
        for axis in 0..2 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    let step = field.largest();
    let columns = ((high[0] - low[0]) / step).ceil() as usize;
    let rows = ((high[1] - low[1]) / step).ceil() as usize;
    for row in 0..=rows.min(2000) {
        for column in 0..=columns.min(2000) {
            let shift = if row % 2 == 0 { 0.0 } else { step / 2.0 };
            offer(
                [
                    low[0] + column as f64 * step + shift,
                    low[1] + row as f64 * step * 0.866,
                ],
                &mut kept,
            );
        }
    }
    kept
}

fn graded_plan(frame: &Frame, field: &Field, angle: f64) -> Result<Plan, Finding> {
    let mut cdt = Cdt::new();
    for points in loops(frame) {
        let mut handles = Vec::new();
        for point in &points {
            handles.push(
                cdt.insert(Point2::new(point[0], point[1]))
                    .map_err(|_| Finding::Triangulation)?,
            );
        }
        for index in 0..handles.len() {
            let (from, to) = (handles[index], handles[(index + 1) % handles.len()]);
            if from != to {
                cdt.add_constraint_and_split(from, to, |position| position);
            }
        }
    }
    for point in seeds(frame, field) {
        cdt.insert(Point2::new(point[0], point[1]))
            .map_err(|_| Finding::Triangulation)?;
    }
    let smallest = frame
        .bolts
        .iter()
        .map(|bolt| bolt.hole.radius)
        .fold(field.smallest(), f64::min);
    let joined = frame.finest.map_or(f64::MAX, |reach| reach / 10.0);
    let parameters = RefinementParameters::<f64>::new()
        .with_angle_limit(AngleLimit::from_deg(angle))
        .with_max_allowed_area(3.0_f64.sqrt() / 4.0 * field.largest() * field.largest())
        .with_min_required_area((smallest / 40.0).min(joined).powi(2))
        .with_max_additional_vertices(200_000);
    if !cdt.refine(parameters).refinement_complete {
        return Err(Finding::Refinement);
    }
    let points: Vec<Point> = cdt
        .vertices()
        .map(|vertex| [vertex.position().x, vertex.position().y])
        .collect();
    let triangles: Vec<[usize; 3]> = cdt
        .inner_faces()
        .map(|face| face.vertices().map(|vertex| vertex.index()))
        .collect();
    let mut plan = Plan {
        points,
        triangles,
        members: Vec::new(),
        adjoining: Vec::new(),
    };
    for region in &frame.regions {
        let inside = |triangle: &usize| {
            let center = plan.centroid(*triangle);
            let drilled = region
                .bolts
                .iter()
                .any(|bolt| frame.bolts[*bolt].hole.contains(center));
            region.contains(center) && !drilled
        };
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let number = |index: usize| args.get(index).and_then(|text| text.parse::<f64>().ok());
    let given = (number(2), number(3), number(4), number(5), number(6));
    let (Some(low), Some(high), Some(growth), Some(layer), Some(share)) = given else {
        println!("usage: mesh_probe <project.mcalc> <low> <high> <growth> <layer> <share>");
        return;
    };
    let joint = match Project::load(&PathBuf::from(&args[1])) {
        Ok(project) => project.joint,
        Err(error) => return println!("project does not load: {error:?}"),
    };
    let coarse = MeshSettings::coarse(&joint);
    match mesh_joint(&joint, &coarse) {
        Ok(mesh) => println!(
            "own coarse: {} nodes, {} plan points, angle {:.1}, aspect {:.1}",
            mesh.nodes.len(),
            mesh.plan.points.len(),
            mesh.report.plan_angle,
            mesh.report.aspect
        ),
        Err(finding) => println!("own coarse: {finding:?}"),
    }
    let placed = joint.bolts();
    let bounds = mcalc_core::geometry::joint_bounds(&joint);
    let extent = bounds.map_or(1.0, |bounds| bounds.width().max(bounds.height()));
    let cap = share * extent;
    let thinnest = placed
        .iter()
        .map(|bolt| bolt.diameter)
        .fold(f64::MAX, f64::min);
    let biggest = placed.iter().map(|bolt| bolt.diameter).fold(0.0, f64::max);
    let size = (high * biggest).min(cap);
    let settings = MeshSettings {
        size,
        layer: layer * thinnest,
        ..coarse
    };
    let outcome = frame(&joint, &settings).and_then(|frame| {
        let zone =
            |(bolt, rings): (&mcalc_core::pattern::Bolt, &mcalc_fem::frame::BoltRings)| Zone {
                center: rings.hole.center,
                reach: rings.head.reach,
                diameter: bolt.diameter,
            };
        let zones = placed.iter().zip(&frame.bolts).map(zone).collect();
        let field = Field {
            low,
            high,
            growth,
            cap,
            zones,
        };
        let plan = graded_plan(&frame, &field, settings.angle)?;
        let pile = extrude(&joint, &frame, &plan, &settings)?;
        let mut mesh = Mesh {
            nodes: pile.nodes,
            elements: pile.elements,
            bodies: pile.bodies,
            mids: pile.mids,
            plan,
            frame,
            interfaces: Vec::new(),
            bolts: Vec::new(),
            faces: Vec::new(),
            report: MeshReport::default(),
        };
        attach(&mut mesh, &joint);
        check(&mut mesh, &joint, settings.size)?;
        Ok(mesh)
    });
    match outcome {
        Ok(mesh) => println!(
            "graded {low}d/{high}d/{growth}, layer {layer}d, cap {cap:.1}: {} nodes, {} plan points, angle {:.1}, aspect {:.1}",
            mesh.nodes.len(), mesh.plan.points.len(), mesh.report.plan_angle, mesh.report.aspect
        ),
        Err(finding) => println!("graded {low}d/{high}d/{growth}, layer {layer}d: {finding:?}"),
    }
}
