// BoltJointCheck - crates/bjc-core/src/validate/fasteners.rs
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
use crate::assembly::JointKind;
use crate::calc::rigid::resultant;
use crate::calc::single::resilience::clamp_length;
use crate::data::{strength, thread};
use crate::endurance::FEWEST_CYCLES;
use crate::fastener::Fastener;
use crate::model::Joint;
use crate::shank::MAX_SECTIONS;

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

/// The listed sections of the shank: no more than MAX_SECTIONS, each with
/// a size, each through the hole, all within the shank length l_1.
fn check_sections(fastener: &Fastener, issues: &mut Vec<Issue>) {
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    let sections = &fastener.shank_sections;
    if sections.len() > MAX_SECTIONS {
        report(
            IssueKind::ShankSections,
            [sections.len() as f64, MAX_SECTIONS as f64],
        );
    }
    for section in sections {
        if section.length <= 0.0 || section.diameter <= 0.0 {
            report(
                IssueKind::ShankSectionSize,
                [section.length, section.diameter],
            );
        } else if section.diameter > fastener.hole_diameter {
            let values = [section.diameter, fastener.hole_diameter];
            report(IssueKind::ShankSectionWide, values);
        }
    }
    let listed = fastener.shank_length - fastener.plain_shank_length();
    let tolerance = 1e-9 * fastener.shank_length.abs().max(1.0);
    if !sections.is_empty() && fastener.plain_shank_length() < -tolerance {
        report(
            IssueKind::ShankSectionsLong,
            [listed, fastener.shank_length],
        );
    }
}

/// The bore of a hollow bolt lies within the core d_3 and every listed
/// section; an own friction radius is positive; finite life counts more
/// than 10^4 load cycles.
fn check_bore(fastener: &Fastener, issues: &mut Vec<Issue>) {
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    if let Some(bore) = fastener.bore {
        let core = thread::lookup(fastener.diameter, fastener.pitch).map(|found| found.d3);
        let listed = fastener.shank_sections.iter().map(|s| s.diameter);
        let smallest = listed.fold(core.unwrap_or(fastener.diameter), f64::min);
        if bore <= 0.0 || bore >= smallest {
            report(IssueKind::BoreSize, [bore, smallest]);
        }
    }
    if let Some(chamfer) = fastener.chamfer {
        let bearing = fastener.head_diameter;
        if chamfer <= fastener.hole_diameter || chamfer >= bearing {
            report(IssueKind::ChamferSize, [chamfer, bearing]);
        }
    }
    if let Some(radius) = fastener.friction_radius.filter(|radius| *radius <= 0.0) {
        report(IssueKind::FrictionRadius, [radius, 0.0]);
    }
    if let Some(cycles) = fastener
        .endurance
        .cycles
        .filter(|cycles| *cycles <= FEWEST_CYCLES)
    {
        report(IssueKind::LoadCycles, [cycles, FEWEST_CYCLES]);
    }
}

/// Hardening coefficient k_v beyond which a value counts as a typing error.
const HARDENING_MAX: f64 = 1.5;

/// The values of a bolt tightened beyond the yield point.
fn check_yielding(fastener: &Fastener, issues: &mut Vec<Issue>) {
    let Some(values) = fastener.beyond_yield else {
        return;
    };
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    let friction = [values.friction_thread_max, fastener.friction_thread];
    if friction[0] < friction[1] {
        report(IssueKind::YieldFriction, friction);
    }
    if !(1.0..=HARDENING_MAX).contains(&values.hardening) {
        report(IssueKind::YieldHardening, [values.hardening, HARDENING_MAX]);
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
    if joint.assembly.has_nut() {
        let needed = clamped + fastener.nut_height();
        if length < needed {
            report(IssueKind::NutPartly, [length, needed]);
        }
    }
    let below = length - clamped;
    let tapped = joint.bodies[0].thickness;
    if joint.assembly.joint_kind == JointKind::Tapped && below > tapped {
        report(IssueKind::BoltTooLong, [below, tapped]);
    }
}

/// Whether the loads strain the bolts along their axes. A torque and a
/// transverse force in the interface pass through friction alone.
fn pulls(joint: &Joint) -> bool {
    resultant(joint).is_ok_and(|total| {
        let [mx, _, mz] = total.moment;
        [total.force[1], mx, mz].iter().any(|part| part.abs() > 0.0)
    })
}

/// The range of the strengths, and the fatigue limit of a fine thread,
/// which VDI 2230 Blatt 1, 5.5.3, states for the coarse thread only.
fn check_strength(joint: &Joint, fastener: &Fastener, issues: &mut Vec<Issue>) {
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    let limit = strength::largest_diameter(fastener.strength);
    if let Some(limit) = limit.filter(|limit| fastener.diameter > *limit) {
        report(IssueKind::StrengthRange, [fastener.diameter, limit]);
    }
    let swings = joint.assembly.load_ratio != 1.0 && pulls(joint);
    if swings && fastener.strength.high_strength() && fastener.fine_thread() {
        let coarse = thread::coarse(fastener.diameter).map_or(0.0, |found| found.pitch);
        report(IssueKind::FineThreadFatigue, [fastener.pitch, coarse]);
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
        super::countersunk::check(joint, fastener, issues);
        check_sections(fastener, issues);
        check_yielding(fastener, issues);
        check_strength(joint, fastener, issues);
        check_bore(fastener, issues);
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
