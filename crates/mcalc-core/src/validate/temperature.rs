// MCalc - crates/mcalc-core/src/validate/temperature.rs
// Checks of the operating temperatures of bodies and bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The thermal preload change runs with the moduli and strengths at room
//! temperature. Bolts of DIN EN ISO 898-1:2013-05 serve from -50 degC to
//! +150 degC (section 1, note 1); up to 150 degC no harmful change of
//! their mechanical properties is known (Annex B). Outside this range the
//! input check warns for every body and bolt.

use super::{Issue, IssueKind};
use crate::model::{Joint, ROOM_TEMPERATURE};

/// Range of operating temperatures in degC without a warning.
pub const TEMPERATURE_RANGE: [f64; 2] = [-50.0, 150.0];

/// The limit of the range that `temperature` passes; none inside it.
fn passed_limit(temperature: f64) -> Option<f64> {
    let [low, high] = TEMPERATURE_RANGE;
    if temperature < low {
        return Some(low);
    }
    (temperature > high).then_some(high)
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
        if let Some(limit) = passed_limit(fastener.temperature) {
            let issue = Issue::new(IssueKind::BoltTemperature, &fastener.name, "");
            issues.push(issue.with([fastener.temperature, limit]));
        }
    }
}
