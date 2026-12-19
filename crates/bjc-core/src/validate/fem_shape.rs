// BoltJointCheck - crates/bjc-core/src/validate/fem_shape.rs
// Shapes that a volume mesh of the joint cannot hold.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The mesh of the finite element calculation needs material to fill:
//! counterbores that lie in their body and beside each other, a bearing
//! ring with a width and bodies that are not too thin for their size. A
//! thin wall beside a hole or counterbore is no finding; the mesher fills
//! it. The findings here are warnings that hold the finite element run
//! back; the bounds are the ones the mesher is qualified for.

use super::bodies::has_outline;
use super::{Issue, IssueKind};
use crate::fastener::Fastener;
use crate::geometry::{body_bounds, edge_distance};
use crate::model::{Body, Bolt, Joint};

/// Smallest bearing diameter as a multiple of the hole diameter.
pub const BEARING_SHARE: f64 = 1.1;
/// Largest extent of the joint in the plan over the thickness of a body.
pub const SLENDERNESS: f64 = 250.0;
/// Counterbores whose depths differ by less than this share of the
/// thickness of their body have one floor.
pub const SAME_DEPTH: f64 = 1e-9;

/// Diameters of the openings and bearings of one bolt.
#[derive(Debug, Clone, Copy)]
struct Sizes {
    hole: f64,
    head: f64,
    nut: f64,
    /// Diameter of the counterbore; zero without one.
    sink: f64,
    /// Diameter of the zone that the mesh fits to the cone of a
    /// countersink; zero without one.
    zone: f64,
}

impl Sizes {
    /// Diameter of the opening in the uppermost body.
    fn opening(&self) -> f64 {
        self.hole.max(self.sink).max(self.zone)
    }

    /// Whether the head bears below the surface of the uppermost body.
    fn sunk(&self) -> bool {
        self.sink > 0.0 || self.zone > 0.0
    }
}

fn sizes(joint: &Joint, bolt: &Bolt) -> Option<Sizes> {
    let kind = joint.fasteners.get(bolt.fastener)?;
    let sizes = Sizes {
        hole: kind.hole_diameter,
        head: kind.bearing_diameter(),
        nut: kind.nut.bearing_diameter,
        sink: kind.counterbore.map_or(0.0, |sink| sink.diameter),
        zone: kind.cone().map_or(0.0, |cone| 2.0 * cone.zone()),
    };
    (sizes.hole > 0.0 && sizes.head > sizes.hole).then_some(sizes)
}

fn check_walls(bolt: &Bolt, sizes: Sizes, joint: &Joint, issues: &mut Vec<Issue>) {
    let outlined: Vec<&Body> = joint
        .bodies
        .iter()
        .filter(|body| has_outline(body))
        .collect();
    let (Some(first), Some(last)) = (outlined.first(), outlined.last()) else {
        return;
    };
    let edge = edge_distance(last, bolt.x, bolt.z);
    if sizes.zone > 0.0 && edge >= sizes.hole / 2.0 {
        if edge < sizes.zone / 2.0 {
            let issue = Issue::new(IssueKind::FemConeOut, &bolt.name, &last.name);
            issues.push(issue.with([sizes.zone / 2.0 - edge, sizes.zone]));
        }
    } else if sizes.sink > 0.0 && edge >= sizes.hole / 2.0 {
        if edge < sizes.sink / 2.0 {
            let issue = Issue::new(IssueKind::FemSinkOut, &bolt.name, &last.name);
            issues.push(issue.with([sizes.sink / 2.0 - edge, sizes.sink]));
        }
    } else if edge >= sizes.hole / 2.0 && edge < sizes.head / 2.0 {
        let issue = Issue::new(IssueKind::HeadOverEdge, &bolt.name, &last.name);
        issues.push(issue.with([sizes.head / 2.0 - edge, sizes.head]));
    }
    let below = edge_distance(first, bolt.x, bolt.z);
    let with_nut = joint.assembly.has_nut();
    if with_nut && below >= sizes.hole / 2.0 && below < sizes.nut / 2.0 {
        let issue = Issue::new(IssueKind::NutOverEdge, &bolt.name, &first.name);
        issues.push(issue.with([sizes.nut / 2.0 - below, sizes.nut]));
    }
}

/// Findings of the bolt against one of the bolts behind it in the list.
fn check_pair(pair: [&Bolt; 2], sizes: [Sizes; 2], with_nut: bool, issues: &mut Vec<Issue>) {
    let distance = (pair[0].x - pair[1].x).hypot(pair[0].z - pair[1].z);
    let gap = distance - (sizes[0].hole + sizes[1].hole) / 2.0;
    if gap < 0.0 {
        return;
    }
    for (own, other) in [(0, 1), (1, 0)] {
        let sunk = sizes[own].sunk();
        let (kind, wide) = match sizes[own].zone > 0.0 {
            true => (IssueKind::FemConeOverlap, sizes[own].zone),
            false => (IssueKind::FemSinkOverlap, sizes[own].sink),
        };
        let between = distance - (wide + sizes[other].opening()) / 2.0;
        // Two openings are named once, from the first bolt.
        let named = own == 0 || !sizes[other].sunk();
        if sunk && named && between < 0.0 {
            let issue = Issue::new(kind, &pair[own].name, &pair[other].name);
            issues.push(issue.with([-between, wide]));
        }
        let bearing = match (sunk, with_nut) {
            (true, true) => sizes[own].nut,
            (true, false) => 0.0,
            (false, true) => sizes[own].head.max(sizes[own].nut),
            (false, false) => sizes[own].head,
        };
        let reach = (bearing + sizes[other].hole) / 2.0;
        if distance < reach {
            let issue = Issue::new(
                IssueKind::FemBearingHole,
                &pair[own].name,
                &pair[other].name,
            );
            issues.push(issue.with([distance, reach]));
        }
    }
}

fn check_rings(joint: &Joint, issues: &mut Vec<Issue>) {
    for index in joint.used_fasteners() {
        let kind = &joint.fasteners[index];
        let hole = kind.hole_diameter;
        let needed = BEARING_SHARE * hole;
        let flat = kind.cone().is_none();
        if flat && kind.head_diameter > hole && kind.head_diameter < needed {
            let issue = Issue::new(IssueKind::FemHeadWidth, &kind.name, "");
            issues.push(issue.with([kind.head_diameter, needed]));
        }
        let nut = kind.nut.bearing_diameter;
        if joint.assembly.has_nut() && hole > 0.0 && nut < needed {
            let issue = Issue::new(IssueKind::FemNutWidth, &kind.name, "");
            issues.push(issue.with([nut, needed]));
        }
    }
}

fn check_heights(joint: &Joint, issues: &mut Vec<Issue>) {
    let outlined = joint.bodies.iter().filter(|body| has_outline(body));
    let extent = outlined
        .map(body_bounds)
        .map(|bounds| bounds.width().max(bounds.height()))
        .fold(0.0, f64::max);
    let needed = extent / SLENDERNESS;
    for body in joint.bodies.iter().filter(|body| has_outline(body)) {
        if body.thickness < needed {
            let issue = Issue::new(IssueKind::FemThinBody, &body.name, "");
            issues.push(issue.with([body.thickness, needed]));
        }
    }
    let Some(top) = joint.bodies.last().filter(|body| has_outline(body)) else {
        return;
    };
    // One layer of elements fills a counterbore, the floor below it or
    // the step between the floors of two counterbores. A countersink has
    // levels at the edge of the head and at the bottom of the cone.
    let mut sinks: Vec<(&Fastener, f64)> = Vec::new();
    for index in joint.used_fasteners() {
        let kind = &joint.fasteners[index];
        if let Some(cone) = kind.cone() {
            sinks.push((kind, cone.bearing_depths()[0]));
            sinks.push((kind, cone.depth()));
        } else if let Some(sink) = kind.counterbore {
            sinks.push((kind, sink.depth));
        }
    }
    for (place, (kind, depth)) in sinks.iter().enumerate() {
        let low = depth.min(top.thickness - depth);
        if low > 0.0 && low < needed / 2.0 {
            let issue = Issue::new(IssueKind::FemThinFloor, &kind.name, "");
            issues.push(issue.with([low, needed / 2.0]));
        }
        for (other, deeper) in &sinks[place + 1..] {
            let step = (depth - deeper).abs();
            if step > SAME_DEPTH * top.thickness && step < needed / 2.0 {
                let issue = Issue::new(IssueKind::FemSinkStep, &kind.name, &other.name);
                issues.push(issue.with([step, needed / 2.0]));
            }
        }
    }
}

pub(super) fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    let bolts = joint.bolts();
    let sizes: Vec<Option<Sizes>> = bolts.iter().map(|bolt| sizes(joint, bolt)).collect();
    let with_nut = joint.assembly.has_nut();
    for (index, bolt) in bolts.iter().enumerate() {
        let Some(own) = sizes[index] else {
            continue;
        };
        check_walls(bolt, own, joint, issues);
        for other in index + 1..bolts.len() {
            if let Some(second) = sizes[other] {
                check_pair([bolt, &bolts[other]], [own, second], with_nut, issues);
            }
        }
    }
    check_rings(joint, issues);
    check_heights(joint, issues);
}
