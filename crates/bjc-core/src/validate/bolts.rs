// BoltJointCheck - crates/bjc-core/src/validate/bolts.rs
// Checks of the bolt patterns and of the holes they need.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::bodies::has_outline;
use super::{Issue, IssueKind};
use crate::fastener::Fastener;
use crate::geometry::edge_distance;
use crate::model::{Body, Bolt, Joint, Layout, Pattern};

fn check_pattern(pattern: &Pattern, issues: &mut Vec<Issue>) {
    let (counts, spacings) = match pattern.layout {
        Layout::Single => (vec![1], vec![]),
        Layout::Line { count, spacing, .. } => (vec![count], vec![spacing]),
        Layout::Circle {
            count, diameter, ..
        } => (vec![count], vec![diameter]),
        Layout::Grid {
            count_x,
            count_z,
            spacing_x,
            spacing_z,
        } => (vec![count_x, count_z], vec![spacing_x, spacing_z]),
    };
    if counts.contains(&0) {
        issues.push(Issue::new(IssueKind::PatternCount, &pattern.name, ""));
    }
    // A spacing only matters where more than one bolt lies along it.
    let needed = counts.iter().zip(&spacings);
    if needed
        .into_iter()
        .any(|(count, spacing)| *count > 1 && *spacing <= 0.0)
    {
        issues.push(Issue::new(IssueKind::PatternSpacing, &pattern.name, ""));
    }
}

/// The whole hole has to lie in the material of every body. A body whose
/// sizes give no outline has its own finding and is left out.
fn check_holes(bolt: &Bolt, bodies: &[Body], hole: f64, issues: &mut Vec<Issue>) {
    for body in bodies.iter().filter(|body| has_outline(body)) {
        let distance = edge_distance(body, bolt.x, bolt.z);
        if distance < hole / 2.0 {
            let issue = Issue::new(IssueKind::BoltOutsideBody, &bolt.name, &body.name);
            issues.push(issue.with([distance, hole / 2.0]));
        }
    }
}

fn check_neighbours(bolt: &Bolt, others: &[Bolt], sizes: &[[f64; 2]], issues: &mut Vec<Issue>) {
    let [own_hole, own_head] = sizes[0];
    for (other, [hole, head]) in others.iter().zip(&sizes[1..]) {
        // Two holes or heads touch at half the sum of their diameters.
        let hole = (own_hole + hole) / 2.0;
        let head = (own_head + head) / 2.0;
        let distance = (bolt.x - other.x).hypot(bolt.z - other.z);
        let kind = match distance {
            d if d < hole => IssueKind::BoltOverlap,
            d if d < head => IssueKind::HeadOverlap,
            _ => continue,
        };
        let limit = if kind == IssueKind::BoltOverlap {
            hole
        } else {
            head
        };
        issues.push(Issue::new(kind, &bolt.name, &other.name).with([distance, limit]));
    }
}

/// Hole and head bearing diameter of the bolt from its fastener type; a
/// countersunk head takes its countersink. Without a usable hole diameter
/// the thread stands for the hole.
fn sizes(joint: &Joint, bolt: &Bolt) -> [f64; 2] {
    let kind = joint.fasteners.get(bolt.fastener);
    let head = |kind: &Fastener| match kind.cone() {
        Some(cone) => 2.0 * cone.top,
        None => kind.head_diameter,
    };
    let given = kind.map_or([0.0, 0.0], |kind| [kind.hole_diameter, head(kind)]);
    let hole = given[0].max(bolt.diameter);
    [hole, given[1].max(hole)]
}

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    let bolts = joint.bolts();
    if bolts.is_empty() {
        issues.push(Issue::new(IssueKind::NoBolts, "", ""));
    }
    for pattern in &joint.patterns {
        check_pattern(pattern, issues);
    }
    let sizes: Vec<[f64; 2]> = bolts.iter().map(|bolt| sizes(joint, bolt)).collect();
    for (index, bolt) in bolts.iter().enumerate() {
        check_holes(bolt, &joint.bodies, sizes[index][0], issues);
        check_neighbours(bolt, &bolts[index + 1..], &sizes[index..], issues);
    }
}
