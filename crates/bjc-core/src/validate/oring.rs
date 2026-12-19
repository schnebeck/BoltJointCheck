// BoltJointCheck - crates/bjc-core/src/validate/oring.rs
// Plausibility of the O-ring in a ring groove.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The size code must stand in DIN ISO 3601-2, Table 7, and a hardness
//! for the ring force must lie in the range of Gent's relation. The
//! installed squeeze (d_2 - h)/d_2 with the nominal cord must lie in the
//! band of Figure 8 d), the ring must fill at most 85 % of the groove
//! section (6.3), and the wall the ring rests at must have the diameter
//! d_7 or d_8 of Table 7 within 1 %. The grooves of the norm meet all
//! three; a groove with its own sizes may not.

use super::{Issue, IssueKind};
use crate::data::oring::FILL_MAX;
use crate::groove::Groove;
use crate::model::Body;
use crate::oring::{fill, squeeze, Pressure, RingForce, HARDNESS_RANGE};

const PERCENT: f64 = 100.0;

/// A share in percent with one decimal, as the messages name it.
fn percent(share: f64) -> f64 {
    (PERCENT * share * 10.0).round() / 10.0
}
/// Share of the diameter by which the resting wall may differ from Table 7.
const WALL_SHARE: f64 = 0.01;

pub fn check(body: &Body, groove: &Groove, issues: &mut Vec<Issue>) {
    let Some(ring) = groove.ring else {
        return;
    };
    let name = &body.name;
    let (Some(size), Some(cord)) = (ring.ring(), ring.cord()) else {
        let issue = Issue::new(IssueKind::RingSize, name, "");
        issues.push(issue.with([f64::from(ring.size), 0.0]));
        return;
    };
    let [low, high] = HARDNESS_RANGE;
    let hard = ring.hardness;
    if ring.force == RingForce::Hardness && !(hard >= low && hard <= high) {
        let issue = Issue::new(IssueKind::RingHardness, name, "");
        issues.push(issue.with([hard, low]));
    }
    let installed = squeeze(size.d2, groove.depth);
    if installed < cord.squeeze_min - 1e-9 {
        let issue = Issue::new(IssueKind::RingSqueezeLow, name, "");
        issues.push(issue.with([percent(installed), percent(cord.squeeze_min)]));
    }
    if installed > cord.squeeze_max + 1e-9 {
        let issue = Issue::new(IssueKind::RingSqueezeHigh, name, "");
        issues.push(issue.with([percent(installed), percent(cord.squeeze_max)]));
    }
    let filled = fill(size.d2, groove.width, groove.depth);
    if filled > FILL_MAX + 1e-9 {
        let issue = Issue::new(IssueKind::RingFill, name, "");
        issues.push(issue.with([percent(filled), percent(FILL_MAX)]));
    }
    let wanted = match ring.pressure {
        Pressure::Inside => size.d7,
        Pressure::Outside => size.d8,
    };
    let Some(wall) = groove.rest_wall() else {
        return;
    };
    if (wall - wanted).abs() > WALL_SHARE * wanted {
        let issue = Issue::new(IssueKind::RingWall, name, "");
        issues.push(issue.with([wall, wanted]));
    }
}
