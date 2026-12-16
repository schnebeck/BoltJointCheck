// MCalc - crates/mcalc-core/src/calc/single/supplied_preload.rs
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
//! F_PA, which holds the relief by eccentric loads, and the transverse
//! force F_Q the interface carries there, from transverse forces and
//! torques alike. The required clamp load is F_Kerf = max(F_KQ, F_KP) with
//! F_KQ = F_Q / mu_T, (R2/1) for the one interface that carries F_Q. F_KQ
//! belongs to loads that the interface has to pass on by friction: without
//! a transverse force or a torque about the bolt axis it is zero, even
//! where the interface shears locally as the parts deform. The
//! clamp load F_KA against opening has no place: the model lets the
//! interface open and shows the open share. The model runs without
//! temperatures, so Delta F_Vth is zero. The bolt with the largest F_Mmin
//! governs.

use super::preload::Preload;
use super::supplied::ClampAt;
use crate::calc::single::equations;
use crate::model::Joint;

/// What R5 asks of the governing bolt, in N.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Required {
    /// Index of the governing bolt among the bolts of the type.
    pub bolt: usize,
    /// Clamp load F_KQ against slipping at that bolt.
    pub friction: f64,
    /// Required clamp load F_Kerf.
    pub clamp: f64,
    /// Change of the plate force F_PA.
    pub relief: f64,
}

/// Sets F_Mmin, F_Mmax and the governing bolt of `preload` from `clamps`
/// and returns what the governing bolt asks for; none without a usable
/// value.
pub(super) fn require(
    joint: &Joint,
    clamps: &[ClampAt],
    preload: &mut Preload,
    alpha: f64,
) -> Option<Required> {
    let assembly = &joint.assembly;
    let transverse = joint
        .loads
        .iter()
        .any(|load| load.force[0] != 0.0 || load.force[2] != 0.0 || load.moment[1] != 0.0);
    let demand = |(bolt, clamp): (usize, &ClampAt)| {
        let friction = if transverse {
            clamp.shear / assembly.friction_interface
        } else {
            0.0
        };
        let required = friction.max(assembly.clamp_load);
        let relief = clamp.relief.max(0.0);
        let least = equations::min_assembly_preload(required, relief, preload.embedding_loss, 0.0);
        let found = Required {
            bolt,
            friction,
            clamp: required,
            relief,
        };
        (found, least)
    };
    let usable = |clamp: &ClampAt| clamp.shear.is_finite() && clamp.relief.is_finite();
    let pairs = clamps.iter().enumerate();
    let mut demands = pairs.filter(|(_, clamp)| usable(clamp)).map(demand);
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
