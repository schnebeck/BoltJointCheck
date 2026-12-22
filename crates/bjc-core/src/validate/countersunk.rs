// BoltJointCheck - crates/bjc-core/src/validate/countersunk.rs
// Checks of countersunk heads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Issue, IssueKind};
use crate::assembly::HeadKind;
use crate::fastener::Fastener;
use crate::model::Joint;

/// A countersunk head needs its sizes, a cone that ends in the uppermost
/// body and a seat without washer and counterbore.
pub(super) fn check(joint: &Joint, fastener: &Fastener, issues: &mut Vec<Issue>) {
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
