// BoltJointCheck - crates/bjc-app/src/fem_doubts.rs
// What a finite element result rests on that keeps its verdict from green.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A note beside the tables does not reach the verdict. The points here do:
//! each of them stands as a proof that does not hold. A sliding state that
//! does not settle and edge pairs without a decision weaken the result of
//! every joint. A preload above the smallest one in service and an internal
//! pressure count where the model calculation cannot stand beside the
//! model, since that one takes F_Vmin and the bending of the cover.

use bjc_core::calc::single::point::point;
use bjc_core::coverage::covered;
use bjc_core::model::Joint;
use bjc_fem::result::{Analysis, Sliding, TypeResult};

use crate::i18n::{fill, tr};
use crate::texts::format_number;

/// Share of the pairs without a decision that the result bears.
const UNDECIDED: f64 = 0.01;
/// Relative surplus of the preload that counts as none.
const SAME: f64 = 1e-3;

/// The largest number of pairs without a decision in one of the steps,
/// where it passes the share the result bears.
fn undecided(analysis: &Analysis) -> Option<usize> {
    let most = analysis.sizes.undecided.into_iter().max()?;
    (most as f64 > UNDECIDED * analysis.sizes.pairs as f64).then_some(most)
}

/// The preload of the model and F_Vmin of the first type whose preload in
/// the model lies above it.
fn preload_above(joint: &Joint, analysis: &Analysis) -> Option<[f64; 2]> {
    let above = |kind: &TypeResult| {
        let least = point(joint, kind.fastener).ok()?.service;
        (kind.preload > least * (1.0 + SAME)).then_some([kind.preload, least])
    };
    analysis.types.iter().find_map(above)
}

pub fn doubts(joint: &Joint, analysis: &Analysis) -> Vec<String> {
    let mut found = Vec::new();
    if analysis.sliding == Sliding::Unsettled {
        found.push(tr("doubt.unsettled").to_string());
    }
    if let Some(count) = undecided(analysis) {
        found.push(fill("doubt.undecided", &[&count.to_string()]));
    }
    if covered(joint) {
        return found;
    }
    if let Some(preloads) = preload_above(joint, analysis) {
        let [given, least] = preloads.map(|preload| format_number(preload, 0));
        found.push(fill("doubt.preload", &[&given, &least]));
    }
    if joint.loads.iter().any(|load| load.plate_pressure) {
        found.push(tr("doubt.pressure").to_string());
    }
    found
}
