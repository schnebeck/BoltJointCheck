// BoltJointCheck - crates/bjc-core/src/validate/groove.rs
// Plausibility of the ring grooves in the interfaces.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A groove lies in the upper face of a body with a body above it, has a
//! width below its diameter and a depth below the body thickness, stays
//! inside the outlines of both bodies and outside the bore of a ring, and
//! keeps clear of every bolt hole. Its O-ring is checked in `oring`.

use super::{Issue, IssueKind};
use crate::groove::Groove;
use crate::model::{Body, Joint, ShapeKind};

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// Length by which a circle of `radius` around `center` passes the
/// outline of the body; negative while it stays inside.
fn beyond_outline(body: &Body, center: [f64; 2], radius: f64) -> f64 {
    let dx = (center[0] - body.x).abs();
    let dz = (center[1] - body.z).abs();
    match body.shape {
        ShapeKind::Rectangle => {
            (dx + radius - body.size_a / 2.0).max(dz + radius - body.size_b / 2.0)
        }
        ShapeKind::Disc | ShapeKind::Ring => dx.hypot(dz) + radius - body.size_a / 2.0,
    }
}

/// Length by which the bore of a ring reaches over a circle of `radius`
/// around `center`; negative while the circle encloses the bore.
fn over_bore(body: &Body, center: [f64; 2], radius: f64) -> f64 {
    if body.shape != ShapeKind::Ring {
        return f64::MIN;
    }
    let apart = (center[0] - body.x).hypot(center[1] - body.z);
    apart + body.size_b / 2.0 - radius
}

fn check_place(joint: &Joint, index: usize, groove: &Groove, issues: &mut Vec<Issue>) {
    let body = &joint.bodies[index];
    let center = [body.x, body.z];
    let mut reach = 0.0_f64;
    for neighbour in [index, index + 1] {
        let other = &joint.bodies[neighbour];
        reach = reach
            .max(beyond_outline(other, center, groove.outer()))
            .max(over_bore(other, center, groove.inner()));
    }
    if reach > 0.0 {
        let issue = Issue::new(IssueKind::GrooveOutside, &body.name, "");
        issues.push(issue.with([reach, groove.diameter]));
    }
    for bolt in joint.bolts() {
        let Some(kind) = joint.fasteners.get(bolt.fastener) else {
            continue;
        };
        let apart = (bolt.x - center[0]).hypot(bolt.z - center[1]);
        let needed = groove.width / 2.0 + kind.hole_diameter / 2.0;
        let overlap = needed - (apart - groove.diameter / 2.0).abs();
        if overlap > 0.0 {
            let issue = Issue::new(IssueKind::GrooveBolt, &body.name, &bolt.name);
            issues.push(issue.with([overlap, kind.hole_diameter]));
        }
    }
}

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    let count = joint.bodies.len();
    for (index, body) in joint.bodies.iter().enumerate() {
        let Some(groove) = &body.groove else {
            continue;
        };
        if index + 1 >= count {
            issues.push(Issue::new(IssueKind::GrooveTop, &body.name, ""));
            continue;
        }
        let shaped = positive(groove.diameter) && positive(groove.width) && positive(groove.depth);
        if !shaped || groove.width >= groove.diameter {
            let issue = Issue::new(IssueKind::GrooveSize, &body.name, "");
            issues.push(issue.with([groove.width, groove.diameter]));
            continue;
        }
        if groove.force < 0.0 || groove.force.is_nan() {
            let issue = Issue::new(IssueKind::GrooveForce, &body.name, "");
            issues.push(issue.with([groove.force, 0.0]));
        }
        if groove.depth >= body.thickness {
            let issue = Issue::new(IssueKind::GrooveDepth, &body.name, "");
            issues.push(issue.with([groove.depth, body.thickness]));
            continue;
        }
        check_place(joint, index, groove, issues);
        super::oring::check(body, groove, issues);
    }
}
