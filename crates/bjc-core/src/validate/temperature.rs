// BoltJointCheck - crates/bjc-core/src/validate/temperature.rs
// Checks of the operating temperatures of bodies and bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Bolts of DIN EN ISO 898-1:2013-05 serve from -50 degC to +150 degC
//! (section 1, note 1); up to 150 degC no harmful change of their mechanical
//! properties is known (Annex B). The input check warns for every part below
//! this range and for a bolt whose strength at its temperature is not
//! known; `hot_body` looks at the strengths of the bodies. Structural and
//! tempering steels relax noticeably from about 240 degC on, aluminium
//! alloys from about 160 degC (VDI 2230 Blatt 1:2015-11, 5.4.2.2); no check
//! takes the loss of preload off.

use super::{Issue, IssueKind};
use crate::data::hot_strength;
use crate::data::strength::proof_stress;
use crate::fastener::Fastener;
use crate::model::{Body, Joint, ROOM_TEMPERATURE};

/// Lowest operating temperature in degC without a warning.
pub const LOWEST_TEMPERATURE: f64 = -50.0;
/// Temperatures in degC from which the preload drops with time by creep of
/// steel and of light alloys.
const RELAXATION: f64 = 240.0;
const RELAXATION_LIGHT: f64 = 160.0;
/// Young's modulus in N/mm^2 below which a metal counts as a light alloy:
/// aluminium has 70 000 to 75 000, magnesium 45 000, cast iron and titanium
/// from 110 000 (Table A9).
const LIGHT_MODULUS: f64 = 90_000.0;

/// The preload of a body that creeps.
fn body_relaxation(body: &Body) -> Option<Issue> {
    let light = body.material.modulus < LIGHT_MODULUS;
    let from = if light { RELAXATION_LIGHT } else { RELAXATION };
    let issue = Issue::new(IssueKind::BodyRelaxation, &body.name, "");
    (body.temperature >= from).then(|| issue.with([body.temperature, from]))
}

/// The strength of the bolt at its operating temperature.
fn bolt(fastener: &Fastener, issues: &mut Vec<Issue>) {
    let temperature = fastener.temperature;
    let mut report = |kind: IssueKind, values: [f64; 2]| {
        issues.push(Issue::new(kind, &fastener.name, "").with(values));
    };
    if let Some(own) = fastener.proof_stress_hot.filter(|own| *own <= 0.0) {
        report(IssueKind::HotProofStress, [own, 0.0]);
        return;
    }
    let known = fastener
        .proof_stress_hot
        .or(fastener.derived_hot_proof_stress());
    if temperature < LOWEST_TEMPERATURE {
        report(
            IssueKind::BoltTemperature,
            [temperature, LOWEST_TEMPERATURE],
        );
    } else if known.is_none() {
        let limit = hot_strength::limit(fastener.strength, fastener.diameter);
        report(IssueKind::BoltTemperature, [temperature, limit]);
    }
    if temperature >= RELAXATION {
        report(IssueKind::BoltRelaxation, [temperature, RELAXATION]);
    }
    let cold = proof_stress(fastener.strength, fastener.diameter);
    let hot = fastener.working_proof_stress();
    if fastener.beyond_yield.is_some() && hot < cold {
        report(IssueKind::YieldHot, [hot, cold]);
    }
}

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    for body in &joint.bodies {
        if body.material.known_proof_stress().is_none() {
            issues.push(Issue::new(IssueKind::ProofStressMissing, &body.name, ""));
        }
        let warm = body.temperature != ROOM_TEMPERATURE;
        if warm && body.material.known_expansion().is_none() {
            issues.push(Issue::new(IssueKind::ExpansionMissing, &body.name, ""));
        }
        if let Some(modulus) = body.modulus_hot.filter(|modulus| *modulus <= 0.0) {
            let issue = Issue::new(IssueKind::HotModulus, &body.name, "");
            issues.push(issue.with([modulus, 0.0]));
        }
        if body.temperature < LOWEST_TEMPERATURE {
            let issue = Issue::new(IssueKind::BodyTemperature, &body.name, "");
            issues.push(issue.with([body.temperature, LOWEST_TEMPERATURE]));
        }
        issues.extend(body_relaxation(body));
    }
    for kind in joint.used_fasteners() {
        let fastener = &joint.fasteners[kind];
        if let Some(modulus) = fastener.modulus_hot.filter(|modulus| *modulus <= 0.0) {
            let issue = Issue::new(IssueKind::HotModulus, &fastener.name, "");
            issues.push(issue.with([modulus, 0.0]));
        }
        bolt(fastener, issues);
    }
}
