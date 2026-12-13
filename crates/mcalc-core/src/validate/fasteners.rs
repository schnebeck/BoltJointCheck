// MCalc - crates/mcalc-core/src/validate/fasteners.rs
// Checks of the fastener types against each other and against the bodies.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A fastener type is checked once a bolt pattern uses it; its name is the
//! subject of its findings.

use super::{Issue, IssueKind};
use crate::assembly::{HeadKind, JointKind};
use crate::calc::single::resilience::clamp_length;
use crate::fastener::Fastener;
use crate::model::Joint;

fn check_sizes(joint: &Joint, fastener: &Fastener, issues: &mut Vec<Issue>) {
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    let hole = fastener.hole_diameter;
    let head = fastener.bearing_diameter();
    if fastener.diameter <= 0.0 {
        report(IssueKind::BoltDiameter, [fastener.diameter, 0.0]);
    }
    if hole <= fastener.diameter {
        report(IssueKind::HoleTooSmall, [hole, fastener.diameter]);
    }
    if head <= hole {
        report(IssueKind::HeadTooSmall, [head, hole]);
    }
    if fastener.outer_diameter <= hole {
        report(IssueKind::OuterTooSmall, [fastener.outer_diameter, hole]);
    }
    if let (Some(bore), Some(top)) = (fastener.counterbore, joint.bodies.last()) {
        if bore.depth <= 0.0 || bore.depth >= top.thickness {
            report(IssueKind::CounterboreDepth, [bore.depth, top.thickness]);
        }
        if bore.diameter <= head {
            report(IssueKind::CounterboreDiameter, [bore.diameter, head]);
        }
    }
}

/// A countersunk head needs its sizes, a cone that ends in the uppermost
/// body and a seat without washer and counterbore.
fn check_countersunk(joint: &Joint, fastener: &Fastener, issues: &mut Vec<Issue>) {
    if fastener.head_kind != HeadKind::Countersunk {
        return;
    }
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    if fastener.counterbore.is_some() || fastener.washer_head.is_some() {
        report(IssueKind::CountersinkFitting, [0.0, 0.0]);
    }
    let (Some(head), Some(cone)) = (fastener.countersunk, fastener.cone()) else {
        report(IssueKind::CountersinkMissing, [0.0, 0.0]);
        return;
    };
    let angle = head.angle > 0.0 && head.angle < 180.0;
    let ordered = head.head_min <= head.head_max && head.head_max <= head.head_theoretical;
    if !angle || !ordered || head.head_min <= cone.inner {
        report(IssueKind::CountersinkSize, [head.head_min, cone.inner]);
    }
    if head.sink_diameter < head.head_min {
        report(
            IssueKind::CountersinkDiameter,
            [head.sink_diameter, head.head_min],
        );
    }
    if let Some(top) = joint.bodies.last() {
        let depth = cone.depth();
        if angle && (depth <= 0.0 || depth >= top.thickness) {
            report(IssueKind::CountersinkDepth, [depth, top.thickness]);
        }
    }
}

fn check_lengths(joint: &Joint, fastener: &Fastener, issues: &mut Vec<Issue>) {
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    let clamped = clamp_length(joint, fastener);
    if fastener.shank_length > clamped {
        report(IssueKind::ShankTooLong, [fastener.shank_length, clamped]);
    }
    let length = fastener.length_below_bearing();
    if length <= clamped {
        report(IssueKind::BoltTooShort, [length, clamped]);
        return;
    }
    let below = length - clamped;
    let tapped = joint.bodies[0].thickness;
    if joint.assembly.joint_kind == JointKind::Tapped && below > tapped {
        report(IssueKind::BoltTooLong, [below, tapped]);
    }
}

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    let missing = |index: usize| index >= joint.fasteners.len();
    for pattern in &joint.patterns {
        if missing(pattern.fastener) {
            issues.push(Issue::new(IssueKind::FastenerMissing, &pattern.name, ""));
        }
    }
    let used = joint.used_fasteners();
    for index in &used {
        let fastener = &joint.fasteners[*index];
        check_sizes(joint, fastener, issues);
        check_countersunk(joint, fastener, issues);
        super::eccentric::check(joint, *index, issues);
        if joint.bodies.len() >= 2 {
            check_lengths(joint, fastener, issues);
        }
    }
    let diameter = |index: &usize| joint.fasteners[*index].diameter;
    if let Some(first) = used.first().map(diameter) {
        if used.iter().any(|index| diameter(index) != first) {
            issues.push(Issue::new(IssueKind::MixedDiameters, "", ""));
        }
    }
}
