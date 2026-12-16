// MCalc - crates/mcalc-core/src/validate/plate.rs
// Checks of a load that is internal pressure on a circular plate.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 2, 6.3.2.4, derives the plate moment for a circular
//! plate clamped all round on a rotationally symmetric bolt array. The
//! input check warns where the bolts do not stand on one circle, and where
//! an eccentric fastener type counts the bending of the plate a second
//! time through the eccentric loading of VDI 2230 Blatt 1.

use super::{Issue, IssueKind};
use crate::model::Joint;

/// Relative spread of the bolt radii that still counts as one circle.
const ROUND: f64 = 1e-6;
/// Fewest bolts of a circle that clamps a plate all round.
const FEWEST_BOLTS: usize = 3;

/// Whether the bolts stand on one circle around their centroid.
fn on_one_circle(joint: &Joint) -> bool {
    let bolts = joint.bolts();
    if bolts.len() < FEWEST_BOLTS {
        return false;
    }
    let count = bolts.len() as f64;
    let x = bolts.iter().map(|bolt| bolt.x).sum::<f64>() / count;
    let z = bolts.iter().map(|bolt| bolt.z).sum::<f64>() / count;
    let radii: Vec<f64> = bolts
        .iter()
        .map(|bolt| (bolt.x - x).hypot(bolt.z - z))
        .collect();
    let largest = radii.iter().copied().fold(0.0, f64::max);
    let smallest = radii.iter().copied().fold(f64::MAX, f64::min);
    largest > 0.0 && largest - smallest <= ROUND * largest
}

pub fn check(joint: &Joint, issues: &mut Vec<Issue>) {
    let round = on_one_circle(joint);
    let eccentric = joint.fasteners.iter().any(|kind| kind.eccentric.is_some());
    for load in joint.loads.iter().filter(|load| load.plate_pressure) {
        if !round {
            issues.push(Issue::new(IssueKind::PlateCircle, &load.name, ""));
        }
        if eccentric {
            issues.push(Issue::new(IssueKind::PlateEccentric, &load.name, ""));
        }
    }
}
