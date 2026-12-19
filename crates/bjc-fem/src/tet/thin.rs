// BoltJointCheck - crates/bjc-fem/src/tet/thin.rs
// Estimate of the surface points before meshing, which finds bodies too thin.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Inside a body the edge length stays below the thickness times the depth
//! of the grade, so a thin plate of a wide joint needs a fine mesh on its
//! whole face. A triangulation with the edge length s holds about
//! 2 / (sqrt(3) s^2) points per area. Summed over the bottom and top face of
//! every body with the size field of the grade, this gives the surface
//! points before any meshing. The grade takes the smallest depth whose
//! estimate fits the point limit; where none up to the deepest fits, the
//! joint is refused as too thin for a free mesh.

use bjc_core::geometry::stack_layers;
use bjc_core::model::{Body, Joint, ShapeKind};

use crate::finding::Finding;
use crate::tet::field::{Field, Grade};
use crate::tet::volume::{too_many, POINT_LIMIT};

/// Samples along each side of the plan of a body.
const SAMPLES: usize = 96;
/// Points per area of a triangulation with unit edge length.
const DENSITY: f64 = 1.1547;

/// Bounds of the plan of the body and whether a plan point lies on it.
fn plan(body: &Body) -> ([f64; 2], [f64; 2], impl Fn(f64, f64) -> bool + '_) {
    let half = match body.shape {
        ShapeKind::Rectangle => [body.size_a / 2.0, body.size_b / 2.0],
        ShapeKind::Disc | ShapeKind::Ring => [body.size_a / 2.0; 2],
    };
    let low = [body.x - half[0], body.z - half[1]];
    let high = [body.x + half[0], body.z + half[1]];
    let on = move |x: f64, z: f64| {
        let reach = (x - body.x).hypot(z - body.z);
        match body.shape {
            ShapeKind::Rectangle => true,
            ShapeKind::Disc => reach <= body.size_a / 2.0,
            ShapeKind::Ring => reach <= body.size_a / 2.0 && reach >= body.size_b / 2.0,
        }
    };
    (low, high, on)
}

/// Points of a face of the body at the height `y`.
fn face(field: &Field, body: &Body, y: f64) -> f64 {
    let (low, high, on) = plan(body);
    let step = [0, 1].map(|axis| (high[axis] - low[axis]) / SAMPLES as f64);
    let cell = step[0] * step[1];
    let mut sum = 0.0;
    for row in 0..SAMPLES {
        let z = low[1] + (row as f64 + 0.5) * step[1];
        for column in 0..SAMPLES {
            let x = low[0] + (column as f64 + 0.5) * step[0];
            if on(x, z) {
                let size = field.size_at([x, y, z]);
                sum += DENSITY * cell / (size * size);
            }
        }
    }
    sum
}

/// Estimated surface points of the joint at the grade, and per body.
pub fn estimate(joint: &Joint, grade: Grade) -> (f64, Vec<f64>) {
    let field = Field::new(joint, grade);
    let layers = stack_layers(joint);
    let bodies: Vec<f64> = joint
        .bodies
        .iter()
        .zip(&layers)
        .map(|(body, [low, high])| face(&field, body, *low) + face(&field, body, *high))
        .collect();
    (bodies.iter().sum(), bodies)
}

/// Largest edge length within a body, in body thicknesses, before the
/// joint counts as too thin for a free mesh.
pub const DEEPEST: f64 = 2.0;
/// Growth of the depth from one step to the next.
pub const STEP: f64 = 1.25;
/// Share of the point limit an estimate may take to be meshed: the surface
/// points of large meshes came out between 0.75 and 1.65 times the estimate.
const FIT: f64 = 0.8;
/// Share of the point limit above which an estimate at the deepest depth
/// refuses the joint without a try.
const REFUSE: f64 = 1.5;
/// Share of the point limit above which an estimate at the deepest depth
/// justifies a refusal by the point limit.
const JUSTIFY: f64 = 0.6;

/// Whether the estimate exceeds the point limit: clearly, so that no try is
/// made, or, `loose`, enough to justify the refusal of a try.
pub fn over(points: f64, loose: bool) -> bool {
    let share = if loose { JUSTIFY } else { REFUSE };
    points > share * POINT_LIMIT as f64
}

/// The grade with the smallest depth whose estimate fits the point limit,
/// up to `DEEPEST`; a joint clearly over the limit there is refused.
pub fn fitted(joint: &Joint, mut grade: Grade) -> Result<Grade, Finding> {
    loop {
        let (points, bodies) = estimate(joint, grade);
        if points <= FIT * POINT_LIMIT as f64 {
            return Ok(grade);
        }
        if grade.depth >= DEEPEST {
            if !over(points, false) {
                return Ok(grade);
            }
            let body = (0..bodies.len()).max_by(|a, b| bodies[*a].total_cmp(&bodies[*b]));
            crate::trace::line(|| {
                let body = body.unwrap_or(0);
                let thickness = joint.bodies.get(body).map_or(0.0, |body| body.thickness);
                format!(
                    "tet mesh: about {points:.0} surface points at depth {DEEPEST}, over the limit; \
                     body {body} of thickness {thickness:.3} holds {:.0} of them",
                    bodies.get(body).copied().unwrap_or(0.0)
                )
            });
            return Err(too_many(points as usize));
        }
        grade.depth = (grade.depth * STEP).min(DEEPEST);
    }
}
