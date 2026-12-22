// BoltJointCheck - crates/bjc-core/src/validate/hot_body.rs
// Checks of the strengths of bodies and washers at the operating temperature.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A strength that a check in service needs and nobody stated leaves the
//! check unproven; the findings name the part. A stated strength needs a
//! source and holds up to the temperature that comes with it.

use super::{Issue, IssueKind};
use crate::hot_body::{is_hot, needed, ROOM_LIMIT};
use crate::model::{Body, Joint};

/// True when a check in service reads a strength of the body that is not
/// known. A body without a proof stress at room temperature has its own
/// finding.
fn missing(joint: &Joint, index: usize) -> bool {
    let body = &joint.bodies[index];
    let needed = needed(joint, index);
    let wall = needed.wall && body.material.known_proof_stress().is_some();
    (needed.pressure && body.working_limit_pressure().is_none())
        || (needed.thread && body.working_thread_strength().is_none())
        || (wall && body.working_proof_stress().is_none())
}

/// The stated strengths next to those of room temperature.
fn stated(body: &Body) -> Vec<Issue> {
    let material = &body.material;
    let cold = [
        material.limit_pressure,
        material.tensile_strength,
        material.shear_strength,
        material.proof_stress,
    ];
    let mut found = Vec::new();
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        found.push(Issue::new(kind, &body.name, "").with(values));
    };
    for (hot, cold) in body.hot.values().into_iter().zip(cold) {
        match hot {
            Some(hot) if hot <= 0.0 => report(IssueKind::HotStrengthValue, [hot, 0.0]),
            Some(hot) if cold > 0.0 && hot > cold => {
                report(IssueKind::HotStrengthHigh, [hot, cold]);
            }
            _ => {}
        }
    }
    if body.hot.source.trim().is_empty() {
        report(IssueKind::HotSourceMissing, [body.temperature, ROOM_LIMIT]);
    }
    if body.hot.up_to < body.temperature {
        let values = [body.temperature, body.hot.up_to];
        report(IssueKind::HotStrengthRange, values);
    }
    found
}

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    for (index, body) in joint.bodies.iter().enumerate() {
        if !is_hot(body.temperature) {
            continue;
        }
        if body.hot.stated() {
            issues.extend(stated(body));
        }
        if missing(joint, index) {
            let issue = Issue::new(IssueKind::HotStrengthMissing, &body.name, "");
            issues.push(issue.with([body.temperature, ROOM_LIMIT]));
        }
    }
    let kind = joint.assembly.joint_kind;
    for index in joint.used_fasteners() {
        let fastener = &joint.fasteners[index];
        let temperature = fastener.temperature;
        let unknown = |washer: &crate::fittings::Washer| {
            let limit = washer.working_limit_pressure(temperature);
            limit.is_none()
        };
        if fastener.washers(kind).any(unknown) {
            let issue = Issue::new(IssueKind::WasherHotMissing, &fastener.name, "");
            issues.push(issue.with([temperature, ROOM_LIMIT]));
        }
    }
}
