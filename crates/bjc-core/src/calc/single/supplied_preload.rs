// BoltJointCheck - crates/bjc-core/src/calc/single/supplied_preload.rs
// Required assembly preloads R5 and R6 from the clamp loads of a model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 2:2014-12, 7.4, R5/R6, takes the minimum and maximum
//! assembly preload from Blatt 1, R5 and R6, with the values of the model:
//! F_Mmin = F_Kerf + F_PA + F_Z, (R5/1), and F_Mmax = alpha_A F_Mmin,
//! (R6/1). At every bolt the model gives the change of the plate force
//! F_PA, which holds the relief by eccentric loads, and the clamp load
//! F_KQ that would just hold the transverse forces and torques passed on
//! there by friction, (R2/1) with the friction force and the friction
//! radius of the model (see `supplied`). The required clamp load is
//! F_Kerf = max(F_KQ, F_KP + F_KA), (R2/4). F_KQ belongs to loads that the interface has
//! to pass on by friction: without a transverse force or a torque about
//! the bolt axis it is zero, even where the interface shears locally as
//! the parts deform. The
//! clamp load F_KA against opening comes from the model calculation of
//! Blatt 1, (R2/3), where that covers the joint; elsewhere it stays open,
//! and the share of the interface that opens is checked instead (see
//! `supplied`). The model runs without temperatures, so Delta F_Vth is zero. The bolt with the largest F_Mmin
//! governs.

use super::preload::Preload;
use super::supplied::ClampAt;
use super::verify_all;
use crate::calc::single::equations;
use crate::coverage::covered;
use crate::model::Joint;

/// What R5 asks of the governing bolt, in N.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Required {
    /// Index of the governing bolt among the bolts of the type.
    pub bolt: usize,
    /// Clamp load F_KQ against slipping at that bolt.
    pub friction: f64,
    /// Clamp load F_KA against opening at that bolt from Blatt 1; none
    /// where the model calculation does not cover the joint.
    pub opening: Option<f64>,
    /// Required clamp load F_Kerf.
    pub clamp: f64,
    /// Change of the plate force F_PA.
    pub relief: f64,
}

/// F_KA of every bolt of the type `kind` from Blatt 1.
fn opening_clamps(joint: &Joint, kind: usize) -> Option<Vec<f64>> {
    if !covered(joint) {
        return None;
    }
    let all = verify_all(joint).ok()?;
    let own = all.into_iter().find(|found| found.fastener == kind)?;
    let demands = own.preload.demands.iter();
    Some(demands.map(|demand| demand.clamp_opening).collect())
}

/// Sets F_Mmin, F_Mmax and the governing bolt of `preload` from `clamps`
/// and returns what the governing bolt asks for; none where a bolt has no
/// usable value, since that one could ask for the most.
pub(super) fn require(
    joint: &Joint,
    kind: usize,
    clamps: &[ClampAt],
    preload: &mut Preload,
    alpha: f64,
) -> Option<Required> {
    let assembly = &joint.assembly;
    let transverse = joint
        .loads
        .iter()
        .any(|load| load.force[0] != 0.0 || load.force[2] != 0.0 || load.moment[1] != 0.0);
    let openings = opening_clamps(joint, kind);
    let demand = |(bolt, clamp): (usize, &ClampAt)| {
        let friction = if transverse { clamp.friction } else { 0.0 };
        let opening = openings.as_ref().and_then(|found| found.get(bolt).copied());
        let required = friction.max(assembly.clamp_load + opening.unwrap_or(0.0));
        let relief = clamp.relief.max(0.0);
        let thermal = preload.thermal.loss_to_keep(required + relief);
        let least =
            equations::min_assembly_preload(required, relief, preload.embedding_loss, thermal);
        let found = Required {
            bolt,
            friction,
            opening,
            clamp: required,
            relief,
        };
        (found, least)
    };
    let usable = |clamp: &ClampAt| clamp.friction.is_finite() && clamp.relief.is_finite();
    if transverse && !clamps.iter().all(usable) {
        return None;
    }
    let mut demands = clamps.iter().enumerate().map(demand);
    let first = demands.next()?;
    let (found, least) = demands.fold(
        first,
        |best, next| if next.1 > best.1 { next } else { best },
    );
    preload.governing = found.bolt;
    preload.required_min = least;
    preload.required_max = alpha * least;
    Some(found)
}
