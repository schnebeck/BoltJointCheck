// BoltJointCheck - crates/bjc-core/src/validate/adjoining.rs
// Plausibility of the adjoining structures and of the faces chosen on them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A structure acts in the finite element model only, so its findings hold
//! that run back and leave the other calculations alone. It stands on the
//! outer face of the first or the last body, inside the outline of that
//! body, and leaves the holes and bearing rings of the bolts free.

use super::bodies::has_outline;
use super::{Issue, IssueKind};
use crate::adjoining::{side, Adjoining, Side};
use crate::fem::BodyFace;
use crate::model::{Body, Joint};

fn positive(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// Whether the sizes describe a structure.
fn sizes_valid(body: &Body, part: &Adjoining) -> bool {
    let second = body.shape != crate::model::ShapeKind::Rectangle || positive(part.size_b);
    let placed = part.x.is_finite() && part.z.is_finite();
    positive(part.size_a) && second && positive(part.height) && placed
}

/// Bolts whose hole or bearing ring on the face of the structure lies in
/// its material.
fn check_bolts(joint: &Joint, body: &Body, part: &Adjoining, below: bool, issues: &mut Vec<Issue>) {
    for bolt in joint.bolts() {
        let Some(kind) = joint.fasteners.get(bolt.fastener) else {
            continue;
        };
        let bearing = if below {
            if joint.assembly.has_nut() {
                kind.nut.bearing_diameter
            } else {
                0.0
            }
        } else {
            let sink = kind.counterbore.map_or(0.0, |bore| bore.diameter);
            let zone = kind.cone().map_or(0.0, |cone| 2.0 * cone.zone());
            kind.bearing_diameter().max(sink).max(zone)
        };
        let diameter = kind.hole_diameter.max(bearing);
        let overlap = part.overlap(body.shape, [bolt.x, bolt.z], diameter / 2.0);
        if overlap > 0.0 {
            let issue = Issue::new(IssueKind::FemAdjoiningBolt, &body.name, &bolt.name);
            issues.push(issue.with([overlap, diameter]));
        }
    }
}

fn check_part(joint: &Joint, index: usize, issues: &mut Vec<Issue>) {
    let body = &joint.bodies[index];
    let Some(part) = body.adjoining else {
        return;
    };
    let Some(place) = side(index, joint.bodies.len()) else {
        issues.push(Issue::new(IssueKind::FemAdjoiningMiddle, &body.name, ""));
        return;
    };
    if !sizes_valid(body, &part) {
        issues.push(Issue::new(IssueKind::FemAdjoiningSize, &body.name, ""));
        return;
    }
    if let Some(wall) = part.wall {
        let widest = part.widest_wall(body.shape);
        if !positive(wall) || wall >= widest {
            let issue = Issue::new(IssueKind::FemAdjoiningWall, &body.name, "");
            issues.push(issue.with([wall, widest]));
            return;
        }
    }
    if !has_outline(body) {
        return;
    }
    let overhang = part.overhang(body);
    if overhang > 0.0 {
        let issue = Issue::new(IssueKind::FemAdjoiningOutside, &body.name, "");
        issues.push(issue.with([overhang, part.size_a]));
    }
    check_bolts(joint, body, &part, place == Side::Below, issues);
}

/// A face that is named on a body has to exist there.
fn check_face(joint: &Joint, face: Option<BodyFace>, issues: &mut Vec<Issue>) {
    let Some(face) = face else {
        return;
    };
    let Some(body) = joint.bodies.get(face.body) else {
        return;
    };
    if !face.face.exists_on(body) {
        issues.push(Issue::new(IssueKind::FemFaceMissing, &body.name, ""));
    }
}

pub(super) fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    for index in 0..joint.bodies.len() {
        check_part(joint, index, issues);
    }
    check_face(joint, joint.fem.support, issues);
    check_face(joint, joint.fem.load, issues);
}
