// BoltJointCheck - crates/bjc-fem/src/seal_result.rs
// O-ring force and squeeze of the grooves after both load steps.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The states of the rings follow from the settled motions of each step:
//! the total force, its mean per length of the centre line and the least
//! squeeze along the groove, where the gap is widest.

use bjc_core::groove::SealLaw;
use bjc_core::model::Joint;
use bjc_core::oring::squeeze;

use crate::result::SealResult;
use crate::seal::Seals;
use crate::steps::Steps;

pub fn seal_results(joint: &Joint, seals: &Seals, steps: &Steps) -> Vec<SealResult> {
    let states = steps
        .settled
        .each_ref()
        .map(|settled| seals.states(&settled.run.moves));
    let mut found = Vec::new();
    for (place, seal) in seals.list.iter().enumerate() {
        let Some(groove) = joint.bodies.get(seal.body).and_then(|body| body.groove) else {
            continue;
        };
        let pair = [states[0][place], states[1][place]];
        let length = groove.length();
        let installed = groove.ring.and_then(|ring| {
            let size = ring.ring()?;
            let cord = ring.cord()?;
            Some([squeeze(size.d2, groove.depth), cord.squeeze_min])
        });
        found.push(SealResult {
            body: seal.body,
            force: pair.map(|state| state.force),
            line: pair.map(|state| state.force / length),
            squeeze: pair.map(|state| state.squeeze),
            installed,
            follows: matches!(groove.law(), SealLaw::Cord { .. }),
        });
    }
    found
}
