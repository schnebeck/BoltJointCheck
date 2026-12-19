// BoltJointCheck - crates/bjc-core/src/validate/eccentric.rs
// Checks of the eccentric values of a fastener type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every value that the joint does not give has to be entered; the hole
//! has to lie inside the interface. The width of the interface should not
//! exceed the limit G or G' of VDI 2230 Blatt 1, R0, and the clamping
//! alone must not open the interface (5.3.2).

use super::{Issue, IssueKind};
use crate::calc::single::eccentric::width_limit;
use crate::calc::single::eccentric_layout::{found, layout};
use crate::model::Joint;

/// The findings of the eccentric values of the fastener type `kind`.
pub fn check(joint: &Joint, kind: usize, issues: &mut Vec<Issue>) {
    let fastener = &joint.fasteners[kind];
    let Some(values) = &fastener.eccentric else {
        return;
    };
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    let given = found(joint, kind, values);
    let half_hole = fastener.hole_diameter / 2.0;
    let mut complete = true;
    let load = values.load_distance.or(given.load_distance);
    if !matches!(load, Some(distance) if distance >= 0.0) {
        report(IssueKind::EccentricLoad, [load.unwrap_or(0.0), 0.0]);
        complete = false;
    }
    let edges = given.edges.map_or([None, None], |edges| edges.map(Some));
    for (value, found) in [values.edge_load, values.edge_far].into_iter().zip(edges) {
        let edge = value.or(found);
        if !matches!(edge, Some(edge) if edge > half_hole) {
            report(IssueKind::EccentricEdge, [edge.unwrap_or(0.0), half_hole]);
            complete = false;
        }
    }
    let breadth = values.breadth.or(given.breadth);
    let positive = |value: Option<f64>| value.is_none_or(|value| value > 0.0);
    if !matches!(breadth, Some(breadth) if breadth > 0.0) {
        report(IssueKind::EccentricBreadth, [breadth.unwrap_or(0.0), 0.0]);
        complete = false;
    }
    if !positive(values.area) || !positive(values.inertia) {
        report(IssueKind::EccentricInterface, [0.0, 0.0]);
        complete = false;
    }
    if !complete {
        return;
    }
    let Ok(found) = layout(joint, kind, values) else {
        report(IssueKind::EccentricLever, [0.0, 0.0]);
        return;
    };
    if found.inertia + found.offset * found.edge * found.area <= 0.0 {
        report(IssueKind::EccentricOpens, [found.offset, found.width]);
    }
    let limit = width_limit(joint, fastener.bearing_diameter());
    if found.width > limit {
        report(IssueKind::EccentricWidth, [found.width, limit]);
    }
}
