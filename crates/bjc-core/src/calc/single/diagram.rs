// BoltJointCheck - crates/bjc-core/src/calc/single/diagram.rs
// Forces and elongations of the joint diagram of a bolting point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! VDI 2230 Blatt 1:2015-11, Figures 5 and 24: the bolt lengthens by
//! f_S = F_V delta_S, the clamped parts shorten by f_P = F_V delta_P. The
//! axial load F_A raises the bolt load by F_SA and relieves the interface
//! by F_PA; both together are F_A.
//!
//! Two states bound the joint in service. With the smallest preload, after
//! embedding, thermal loss and the scatter of tightening, the bolt with the
//! smallest residual clamp load F_KRmin decides, (R12/1). With the largest
//! preload the bolt with the largest axial load decides, and its load is
//! F_Smax of (R8/1). The load introduction factor of each state is the one
//! its check takes, so without a given factor the split of F_A differs
//! between both states.

use super::{verify_all, Verification};
use crate::model::Joint;

/// One state of a bolting point in service; forces in N.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// Name of the bolt.
    pub bolt: String,
    /// Preload F_V without the axial load.
    pub preload: f64,
    /// Additional bolt load F_SA; negative under a pressing load.
    pub additional: f64,
    /// Relief F_PA of the interface; negative under a pressing load.
    pub relieved: f64,
}

impl State {
    /// Axial load F_A = F_SA + F_PA.
    pub fn axial(&self) -> f64 {
        self.additional + self.relieved
    }

    /// Bolt load F_S = F_V + F_SA.
    pub fn bolt_load(&self) -> f64 {
        self.preload + self.additional
    }

    /// Residual clamp load F_KR = F_V - F_PA.
    pub fn clamp(&self) -> f64 {
        self.preload - self.relieved
    }
}

/// Joint diagram of the bolts of one fastener type.
#[derive(Debug, Clone, PartialEq)]
pub struct JointDiagram {
    /// Name of the fastener type.
    pub fastener: String,
    /// Resilience delta_S of the bolt in mm/N.
    pub bolt: f64,
    /// Resilience delta_P of the clamped parts in mm/N.
    pub parts: f64,
    pub smallest: State,
    /// Clamp load F_Kerf that the bolt of `smallest` requires, (R2/4).
    pub required: f64,
    pub largest: State,
    /// Permitted assembly preload F_Mzul in N; the preload of `largest`
    /// exceeds it by a thermal gain.
    pub permitted: f64,
}

/// The diagram of `found`. None where straight lines from the preload do
/// not show the joint: beyond the yield point, where the preload drops under
/// the first loading, and with a working moment M_B, which loads bolt and
/// interface beside F_A.
fn of_type(joint: &Joint, found: &Verification) -> Option<JointDiagram> {
    let moment = found.eccentric.is_some_and(|values| values.moment != 0.0);
    if moment || found.checks.yielding.is_some() || found.taken.is_some() {
        return None;
    }
    let mut bolts = joint.bolts();
    bolts.retain(|bolt| bolt.fastener == found.fastener);
    let demands = found.preload.demands.iter().zip(&bolts);
    let (least, least_bolt) = demands
        .clone()
        .min_by(|a, b| a.0.clamp_residual.total_cmp(&b.0.clamp_residual))?;
    // The first one of bolts with the same load.
    let (most, most_bolt) = demands
        .rev()
        .max_by(|a, b| a.0.axial.total_cmp(&b.0.axial))?;
    let additional = found.checks.additional_load;
    Some(JointDiagram {
        fastener: joint.fasteners[found.fastener].name.clone(),
        bolt: found.resilience.bolt,
        parts: found
            .eccentric
            .map_or(found.resilience.parts, |values| values.parts_clamping),
        smallest: State {
            bolt: least_bolt.name.clone(),
            preload: least.clamp_residual + least.relieved,
            additional: least.axial - least.relieved,
            relieved: least.relieved,
        },
        required: least.clamp_required,
        largest: State {
            bolt: most_bolt.name.clone(),
            preload: found.checks.bolt_load - additional,
            additional,
            relieved: most.axial.max(0.0) - additional,
        },
        permitted: found.preload.permitted,
    })
}

/// The diagrams of all fastener types in use; empty without a result.
pub fn diagrams(joint: &Joint) -> Vec<JointDiagram> {
    let all = verify_all(joint).unwrap_or_default();
    all.iter()
        .filter_map(|found| of_type(joint, found))
        .collect()
}
