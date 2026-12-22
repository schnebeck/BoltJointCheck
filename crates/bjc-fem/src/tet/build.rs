// BoltJointCheck - crates/bjc-fem/src/tet/build.rs
// The kernel's mesh of a joint from the free tetrahedral mesher.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Instant;

use bjc_core::fem::MeshLevel;
use bjc_core::model::Joint;
use tet_mesher::improve;
use tet_mesher::shape::volume6;

use crate::check_measure::{expected_volume, pairs, shapes};
use crate::check_topology::corners;
use crate::check_topology::orientation;
use crate::finding::Finding;
use crate::imported::from_msh;
use crate::imported_sets::body_faces;
use crate::mesh::Mesh;
use crate::tet::export::to_msh;
use crate::tet::field::Grade;
use crate::tet::ring_share::cut_rings;
use crate::tet::sink::fit_points;
use crate::tet::surface::surface;
use crate::tet::thin::{fitted, DEEPEST, STEP};
use crate::tet::volume::volume;

/// Grade and number of sides of a hole polygon for the mesh level. The
/// factors low, high, growth and optionally depth of the grade can be given
/// for studies as numbers in BJC_FEM_TET_GRADE.
pub fn grade(level: MeshLevel) -> (Grade, usize) {
    let (base, sides) = match level {
        MeshLevel::Coarse => (Grade::COARSE, 8),
        MeshLevel::Fine => (Grade::FINE, 16),
    };
    let given: Vec<f64> = std::env::var("BJC_FEM_TET_GRADE")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|word| word.parse().ok())
        .collect();
    let grade = match given[..] {
        [low, high, growth] => Grade {
            low,
            high,
            growth,
            ..base
        },
        [low, high, growth, depth] => Grade {
            low,
            high,
            growth,
            depth,
            ..base
        },
        _ => base,
    };
    (grade, sides)
}

/// Surplus on the growth that the share over the limit asks for.
const MARGIN: f64 = 1.1;

/// The mesh of the joint. Thin bodies bound the edge length by their
/// thickness; the grade takes the depth whose estimated points fit the
/// limit (see `thin`). A mesh over the limit all the same is tried again
/// with that bound grown by the root of the surplus, since the points of a
/// plate grow with the inverse square of the edge length, up to `DEEPEST`.
/// A retry that does not lower the count ends it: the points then lie in
/// bodies too thick for the bound to reach. A mesh that does not close is
/// tried again with outlines joined that run farther apart, since the
/// strip between two outlines can leave wedges no tetrahedron fits. A mesh
/// that still does not close with the fine bearing rings is tried once more
/// without them: rings of heads that overlap, or that come within a
/// fraction of a millimetre of an outline, can leave faces the mesher
/// cannot close.
pub fn tet_mesh(joint: &Joint) -> Result<Mesh, Finding> {
    let (grade, segments) = grade(joint.fem.mesh);
    tet_mesh_graded(joint, grade, segments)
}

/// The mesh of the joint with the given grade and sides of a hole polygon.
pub fn tet_mesh_graded(joint: &Joint, grade: Grade, segments: usize) -> Result<Mesh, Finding> {
    let start = Instant::now();
    let wanted = grade;
    let mut grade = fitted(joint, grade)?;
    let mut last = usize::MAX;
    loop {
        let result = attempt(joint, grade, segments);
        let open = matches!(&result, Err(finding) if !matches!(finding, Finding::NodeLimit { .. }));
        if open && grade.reach < Grade::WIDE {
            crate::trace::line(|| format!("tet mesh: {result:?}, again with outlines joined"));
            grade.reach = Grade::WIDE;
            continue;
        }
        if open && grade.bearing {
            crate::trace::line(|| {
                format!("tet mesh: {result:?} with bearing rings, again without")
            });
            grade.bearing = false;
            continue;
        }
        let Err(Finding::NodeLimit { nodes, limit }) = result else {
            return result.map(|mut mesh| {
                mesh.report.seconds = start.elapsed().as_secs_f64();
                mesh.report.coarsened = grade.depth > wanted.depth;
                mesh.report.plain_rings = wanted.bearing && !grade.bearing;
                mesh
            });
        };
        if grade.depth >= DEEPEST || nodes >= last {
            return result;
        }
        last = nodes;
        let surplus = (nodes as f64 / limit as f64).sqrt() * MARGIN;
        grade.depth = (grade.depth * surplus.max(STEP)).min(DEEPEST);
        crate::trace::line(|| {
            let seconds = start.elapsed().as_secs_f64();
            format!(
                "tet mesh: {nodes} nodes at {seconds:.2} s, depth {:.2}",
                grade.depth
            )
        });
    }
}

/// Surface, volume, quality improvement, the fit to the cones of
/// countersinks and second order nodes.
fn attempt(joint: &Joint, grade: Grade, segments: usize) -> Result<Mesh, Finding> {
    let start = Instant::now();
    let mut laps = Vec::new();
    let mut lap = |name: &str| laps.push(format!("{name} {:.2}", start.elapsed().as_secs_f64()));
    let shells = surface(joint, grade, segments)?;
    lap("surface");
    let mut solid = volume(&shells)?;
    lap("volume");
    let report = improve(&mut solid.mesh);
    lap("improve");
    fit_points(&mut solid.mesh, &shells.frame, joint)?;
    lap("fit");
    let mut mesh = from_msh(&to_msh(&solid), joint)?;
    mesh.frame = shells.frame.clone();
    mesh.faces = body_faces(&mesh, joint);
    mesh.report.welded = mesh.frame.welded;
    mesh.report.cut = cut_rings(&mesh, joint);
    lap("import");
    checks(&mut mesh, joint, shells.field.smallest())?;
    lap("checks");
    mesh.report.seconds = start.elapsed().as_secs_f64();
    crate::trace::line(|| format!("tet mesh: seconds after {}", laps.join(", ")));
    crate::trace::line(|| {
        let nodes = mesh.nodes.len();
        let elements = mesh.elements.len();
        let seconds = mesh.report.seconds;
        format!("tet mesh: {nodes} nodes, {elements} elements, {seconds:.3} s, {report}")
    });
    Ok(mesh)
}

/// Relative difference between the meshed volume of a body and its volume
/// with true circles that is reported.
const VOLUME: f64 = 1e-6;
/// Relative difference that refuses the mesh: a part of the body is lost or
/// doubled, beyond what polygons in place of circles change.
const LOST: f64 = 1e-2;

/// Share of the groove volume by which the volume of a body with a ring
/// groove may differ; beyond it the mesh does not form the groove.
const GROOVE: f64 = 0.02;

/// Volume by which joined loops may change the body: the largest shift of
/// a loop along the outline and the bore, over the thickness.
fn welded(mesh: &Mesh, joint: &Joint, body: usize) -> f64 {
    let region = &mesh.frame.regions[body];
    let around = |points: &[[f64; 2]]| {
        let side = |at: usize| {
            let [a, b] = [points[at], points[(at + 1) % points.len()]];
            (b[0] - a[0]).hypot(b[1] - a[1])
        };
        (0..points.len()).map(side).sum::<f64>()
    };
    let bore = region
        .bore
        .as_ref()
        .map_or(0.0, |ring| around(&ring.points));
    let length = around(&region.outer) + bore;
    mesh.frame.welded * length * joint.bodies[body].thickness
}

/// The checks of the kernel that hold for a free mesh: no element turns
/// over, paired nodes coincide. The volumes, which the round walls give
/// with true circles, and the shapes are reported; a body with a ring
/// groove must keep its volume within a share of the groove volume; the
/// shapes of the extruding mesher bound the aspect, which a free mesh may
/// pass in thin places.
fn checks(mesh: &mut Mesh, joint: &Joint, size: f64) -> Result<(), Finding> {
    orientation(mesh)?;
    pairs(mesh, size)?;
    for body in 0..mesh.bodies.len() {
        let elements = mesh.bodies[body].elements.clone();
        let found: f64 = elements
            .map(|element| volume6(corners(mesh, element)) / 6.0)
            .sum();
        let round = expected_volume(mesh, joint, body, false);
        mesh.report.circle_effect.push((found - round) / round);
        if (found - round).abs() > VOLUME * round {
            crate::trace::line(|| {
                format!("tet mesh: body {body} volume {found:.1}, round {round:.1}")
            });
        }
        if (found - round).abs() > LOST * round + welded(mesh, joint, body) {
            return Err(Finding::Volume {
                body,
                expected: round,
                found,
            });
        }
        let part = &joint.bodies[body];
        let groove = part
            .groove
            .map_or(0.0, |groove| groove.area() * groove.depth);
        let off = (found - round).abs();
        if groove > 0.0 && off > GROOVE * groove + welded(mesh, joint, body) {
            let share = off / groove;
            return Err(Finding::GrooveVolume {
                body,
                groove,
                share,
            });
        }
    }
    match shapes(mesh) {
        Ok((_, aspect)) => mesh.report.aspect = aspect,
        Err(finding) => crate::trace::line(|| format!("tet mesh: {finding:?}")),
    }
    for (bolt, sets) in mesh.bolts.iter().enumerate() {
        let counts = [sets.head.len(), sets.thread.len(), sets.nut.len()];
        if sets.head.is_empty() || counts[1] + counts[2] == 0 {
            crate::trace::line(|| format!("tet mesh: bolt {bolt} sets {counts:?} are empty"));
            return Err(Finding::Settings);
        }
    }
    Ok(())
}
