// BoltJointCheck - crates/bjc-core/src/validate/temperature.rs
// Checks of the operating temperatures of bodies and bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Bodies count with their strengths at room temperature. Bolts of DIN EN
//! ISO 898-1:2013-05 serve from -50 degC to +150 degC (section 1, note 1);
//! up to 150 degC no harmful change of their mechanical properties is known
//! (Annex B). Outside this range the input check warns for every body, and
//! for a bolt below it or where no strength at its temperature is known.
//! Steel relaxes noticeably from about 240 degC on (VDI 2230 Blatt
//! 1:2015-11, 5.4.2.2); no check takes the loss of preload off.

use super::{Issue, IssueKind};
use crate::data::hot_strength;
use crate::data::strength::proof_stress;
use crate::fastener::Fastener;
use crate::model::{Joint, ROOM_TEMPERATURE};

/// Range of operating temperatures in degC without a warning.
pub const TEMPERATURE_RANGE: [f64; 2] = [-50.0, 150.0];
/// Temperature in degC from which the preload of steel bolts drops with time.
const RELAXATION: f64 = 240.0;

/// The limit of the range that `temperature` passes; none inside it.
fn passed_limit(temperature: f64) -> Option<f64> {
    let [low, high] = TEMPERATURE_RANGE;
    if temperature < low {
        return Some(low);
    }
    (temperature > high).then_some(high)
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
    if temperature < TEMPERATURE_RANGE[0] {
        report(
            IssueKind::BoltTemperature,
            [temperature, TEMPERATURE_RANGE[0]],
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
        if let Some(limit) = passed_limit(body.temperature) {
            let issue = Issue::new(IssueKind::BodyTemperature, &body.name, "");
            issues.push(issue.with([body.temperature, limit]));
        }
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
