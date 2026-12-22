// BoltJointCheck - crates/bjc-core/src/validate/values.rs
// Checks of the single values of the joint and of its fastener types.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The formulas divide by these values or scale with them, so each has a
//! range: coefficients of friction, moduli and the utilization above zero,
//! the tightening factor and the number of interfaces from one, amounts
//! and lengths from zero, ratios between zero and one. A value outside its
//! range is named here with the input it belongs to, so that no
//! calculation starts with it. A value that is not a number fails every
//! comparison and is reported like one outside the range.

use super::{Issue, IssueKind};
use crate::fastener::Fastener;
use crate::introduction::Introduction;
use crate::model::Joint;

/// Micrometres in a millimetre: the amount of embedding is stored in mm
/// and entered in micrometres.
const MICROMETRES: f64 = 1000.0;

fn positive(value: f64) -> bool {
    value > 0.0
}

fn not_negative(value: f64) -> bool {
    value >= 0.0
}

fn at_least_one(value: f64) -> bool {
    value >= 1.0
}

fn share(value: f64) -> bool {
    (0.0..=1.0).contains(&value)
}

fn load_ratio(value: f64) -> bool {
    (-1.0..=1.0).contains(&value)
}

/// The values that hold for the whole joint.
fn check_assembly(joint: &Joint, issues: &mut Vec<Issue>) {
    let assembly = &joint.assembly;
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, "", "").with(values));
    };
    if !positive(assembly.friction_interface) {
        let values = [assembly.friction_interface, 0.0];
        report(IssueKind::FrictionInterface, values);
    }
    if !at_least_one(assembly.interfaces) {
        report(IssueKind::InterfaceCount, [assembly.interfaces, 1.0]);
    } else if joint.bodies.len() >= 2 {
        // Friction acts in the interfaces that the stack has, no others.
        let there = (joint.bodies.len() - 1) as f64;
        if assembly.interfaces > there || assembly.interfaces.fract() != 0.0 {
            report(IssueKind::InterfacesMissing, [assembly.interfaces, there]);
        }
    }
    if !load_ratio(assembly.load_ratio) {
        report(IssueKind::LoadRatio, [assembly.load_ratio, 1.0]);
    }
    if !not_negative(assembly.clamp_load) {
        report(IssueKind::ClampLoad, [assembly.clamp_load, 0.0]);
    }
    match assembly.introduction {
        Introduction::Given { factor } if !share(factor) => {
            report(IssueKind::IntroductionFactor, [factor, 1.0]);
        }
        Introduction::Table { offset, lever, .. }
            if !(not_negative(offset) && not_negative(lever)) =>
        {
            report(IssueKind::IntroductionLengths, [offset, lever]);
        }
        Introduction::Table { case, .. } if !case.fits(assembly.joint_kind) => {
            report(IssueKind::IntroductionTapped, [0.0, 0.0]);
        }
        _ => {}
    }
}

/// The values of one fastener type.
fn check_fastener(joint: &Joint, fastener: &Fastener, issues: &mut Vec<Issue>) {
    let kind = joint.assembly.joint_kind;
    let hole = fastener.hole_diameter;
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    let friction = [fastener.friction_thread, fastener.friction_head];
    if !friction.into_iter().all(positive) {
        report(IssueKind::BoltFriction, friction);
    }
    if !at_least_one(fastener.tightening_factor) {
        let values = [fastener.tightening_factor, 1.0];
        report(IssueKind::TighteningFactor, values);
    }
    if !positive(fastener.utilization) {
        report(IssueKind::Utilization, [fastener.utilization, 0.0]);
    }
    let elasticity = [fastener.modulus_bolt, fastener.expansion];
    if !elasticity.into_iter().all(positive) {
        report(IssueKind::BoltElasticity, elasticity);
    }
    if !not_negative(fastener.embedding) {
        let entered = fastener.embedding * MICROMETRES;
        report(IssueKind::EmbeddingAmount, [entered, 0.0]);
    }
    if !not_negative(fastener.shank_length) {
        report(IssueKind::ShankLength, [fastener.shank_length, 0.0]);
    }
    // Without a nut its bearing only has to be a size.
    let nut = fastener.nut.bearing_diameter;
    let least = if kind.has_nut() { hole } else { 0.0 };
    if !positive(nut - least) {
        report(IssueKind::NutBearing, [nut, hole]);
    }
    if let Some(interface) = fastener.interface_bearing {
        if !positive(interface - hole) {
            report(IssueKind::InterfaceBearing, [interface, hole]);
        }
    }
    if let Some(row) = fastener.shearing.row {
        if !(at_least_one(row.count) && positive(row.pitch)) {
            report(IssueKind::ShearRow, [row.count, row.pitch]);
        }
    }
    for washer in fastener.washers(kind) {
        if !washer.usable() {
            report(IssueKind::WasherSize, [washer.inner, washer.outer]);
        }
    }
}

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    check_assembly(joint, issues);
    for index in joint.used_fasteners() {
        check_fastener(joint, &joint.fasteners[index], issues);
    }
}
