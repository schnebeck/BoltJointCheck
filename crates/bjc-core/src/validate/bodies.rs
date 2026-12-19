// BoltJointCheck - crates/bjc-core/src/validate/bodies.rs
// Checks of the clamped bodies: sizes, outlines and materials.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Issue, IssueKind};
use crate::geometry::body_bounds;
use crate::model::{Body, Joint, ShapeKind};

fn sizes_positive(body: &Body) -> bool {
    let needs_second_size = body.shape != ShapeKind::Disc;
    let second_size_bad = needs_second_size && body.size_b <= 0.0;
    body.size_a > 0.0 && !second_size_bad && body.thickness > 0.0
}

fn bore_too_wide(body: &Body) -> bool {
    body.shape == ShapeKind::Ring && body.size_b >= body.size_a
}

/// True if the sizes describe an outline. Checks of the place of a bolt in
/// the body only have a meaning then.
pub(super) fn has_outline(body: &Body) -> bool {
    sizes_positive(body) && !bore_too_wide(body)
}

fn check_body(body: &Body, issues: &mut Vec<Issue>) {
    if !sizes_positive(body) {
        issues.push(Issue::new(IssueKind::BodySize, &body.name, ""));
    }
    if bore_too_wide(body) {
        let sizes = [body.size_a, body.size_b];
        issues.push(Issue::new(IssueKind::RingBore, &body.name, "").with(sizes));
    }
    if !body.material.usable() {
        issues.push(Issue::new(IssueKind::BodyMaterial, &body.name, ""));
    }
}

/// True if the bounding rectangles of the outlines share an area.
fn reaches_over(upper: &Body, lower: &Body) -> bool {
    let a = body_bounds(upper);
    let b = body_bounds(lower);
    (0..2).all(|axis| a.min[axis] < b.max[axis] && b.min[axis] < a.max[axis])
}

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    match joint.bodies.len() {
        0 => issues.push(Issue::new(IssueKind::NoBodies, "", "")),
        1 => issues.push(Issue::new(IssueKind::SingleBody, "", "")),
        _ => {}
    }
    for body in &joint.bodies {
        check_body(body, issues);
    }
    for pair in joint.bodies.windows(2) {
        if !reaches_over(&pair[1], &pair[0]) {
            let issue = Issue::new(IssueKind::BodyApart, &pair[1].name, &pair[0].name);
            issues.push(issue);
        }
    }
}
