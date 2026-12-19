// BoltJointCheck - crates/bjc-app/src/fem_findings.rs
// Words for the refusals of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_fem::Finding;

use crate::fem_run::Failure;
use crate::i18n::{fill, tr};
use crate::texts::{format_number, plain_number};

const PERCENT: f64 = 100.0;

/// Number of an element of the joint as the user counts it.
fn place(index: usize) -> String {
    (index + 1).to_string()
}

/// The refusal of the kernel in words.
pub fn finding_text(finding: &Finding) -> String {
    let one = |key: &'static str, index: usize| fill(key, &[&place(index)]);
    let sizes = |key: &'static str, index: usize, expected: f64, found: f64| {
        let numbers = [plain_number(expected), plain_number(found)];
        fill(key, &[&place(index), &numbers[0], &numbers[1]])
    };
    match finding {
        Finding::NoBodies => tr("finding.no_bodies").to_string(),
        Finding::BodySize { body } => one("finding.body_size", *body),
        Finding::BoltSize { bolt } => one("finding.bolt_size", *bolt),
        Finding::Countersink { bolt } => one("finding.countersink", *bolt),
        Finding::Groove { body } => one("finding.groove", *body),
        Finding::Settings => tr("finding.settings").to_string(),
        Finding::NodeLimit { nodes, limit } => fill(
            "finding.node_limit",
            &[&nodes.to_string(), &limit.to_string()],
        ),
        Finding::TimeLimit => tr("finding.time_limit").to_string(),
        Finding::Refinement => tr("finding.refinement").to_string(),
        Finding::Triangulation => tr("finding.triangulation").to_string(),
        Finding::EmptyBody { body } => one("finding.empty_body", *body),
        Finding::Inverted { element } => one("finding.inverted", *element),
        Finding::OpenSurface { body } => one("finding.open_surface", *body),
        Finding::HoleCount {
            body,
            expected,
            found,
        } => sizes("finding.hole_count", *body, *expected as f64, *found as f64),
        Finding::Volume {
            body,
            expected,
            found,
        } => sizes("finding.volume", *body, *expected, *found),
        Finding::GrooveVolume {
            body,
            groove,
            share,
        } => {
            let percent = (PERCENT * share * 10.0).round() / 10.0;
            sizes("finding.groove_volume", *body, percent, groove.round())
        }
        Finding::BearingArea {
            bolt,
            expected,
            found,
        } => sizes("finding.bearing_area", *bolt, *expected, *found),
        Finding::PlanAngle { found, bound } => fill(
            "finding.plan_angle",
            &[&plain_number(*found), &plain_number(*bound)],
        ),
        Finding::Aspect {
            element,
            found,
            bound,
        } => sizes("finding.aspect", *element, *bound, *found),
        Finding::InterfacePair { interface } => one("finding.interface_pair", *interface),
        Finding::Model => tr("finding.model").to_string(),
        Finding::Material { material } => one("finding.material", *material),
        Finding::SystemLimit { unknowns, entries } => fill(
            "finding.system_limit",
            &[&unknowns.to_string(), &entries.to_string()],
        ),
        Finding::NotHeld => tr("finding.not_held").to_string(),
        Finding::Residual { found } => fill("finding.residual", &[&format!("{found:.1e}")]),
        Finding::Internal(detail) => fill("finding.internal", &[detail]),
        Finding::Setup => tr("finding.setup").to_string(),
        Finding::Fastener { fastener } => one("finding.fastener", *fastener),
        Finding::BoltSets { bolt } => one("finding.bolt_sets", *bolt),
        Finding::SolidHead { bolt } => one("finding.solid_head", *bolt),
        Finding::Contact { rounds } => fill("finding.contact", &[&rounds.to_string()]),
        Finding::Stopped => tr("finding.stopped").to_string(),
        Finding::Duration { seconds } => fill("finding.duration", &[&format_number(*seconds, 0)]),
    }
}

/// Why the calculation shows no tables.
pub fn failure_text(failure: &Failure) -> String {
    match failure {
        Failure::Input => tr("fem.blocked").to_string(),
        Failure::Worker => tr("fem.worker_failed").to_string(),
        Failure::Finding(finding) => fill("fem.no_result", &[&finding_text(finding)]),
    }
}
