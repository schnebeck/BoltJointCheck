// BoltJointCheck - crates/bjc-core/src/calc/single/supplied_shortage.rs
// Clamp loads of a model whose preload lies above the smallest one in service.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::preload::Preload;
use super::supplied::Supplied;
use super::yielding::Yielding;

/// Relative difference of preloads that counts as none.
const SAME_PRELOAD: f64 = 1e-6;

/// Preload that the model has beyond the smallest one in service of every
/// bolt; empty where it has none. A bolt tightened beyond the yield point
/// loses preload under the first loading, Blatt 1, Eq. (166), which the
/// model with its elastic bolts does not follow, and a preload given for
/// the model can lie above F_Vmin.
pub(super) fn shortage(
    supplied: &Supplied,
    preload: &Preload,
    factor: f64,
    beyond: &[Yielding],
) -> Vec<f64> {
    let room = preload.permitted / factor - preload.embedding_loss;
    let service = room - preload.thermal.at(room).max(0.0);
    let least = |bolt: usize| beyond.get(bolt).map_or(service, |own| own.preload_min);
    let found: Vec<f64> = (0..supplied.forces.len())
        .map(|bolt| (supplied.preload - least(bolt)).max(0.0))
        .collect();
    let counts = |value: &f64| *value > SAME_PRELOAD * supplied.preload;
    if found.iter().any(counts) {
        found
    } else {
        Vec::new()
    }
}

/// Results of the model with the clamp loads lowered by `shortage` at every
/// bolt.
pub(super) fn lowered(supplied: &Supplied, shortage: &[f64]) -> Supplied {
    let mut found = supplied.clone();
    found.clamp -= shortage.iter().sum::<f64>();
    let clamps = found.clamps.iter_mut().flatten();
    for (clamp, shortage) in clamps.zip(shortage) {
        let left = clamp.residual - shortage;
        if clamp.residual > 0.0 {
            clamp.slip *= left / clamp.residual;
        }
        clamp.residual = left;
    }
    found
}
