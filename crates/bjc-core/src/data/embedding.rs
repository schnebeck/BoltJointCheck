// BoltJointCheck - crates/bjc-core/src/data/embedding.rs
// Guide values for the amount of embedding.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, Table 5: guide values for bolts, nuts and
//! compact clamped parts of steel without coatings.

use serde::{Deserialize, Serialize};

use crate::assembly::JointKind;
use crate::fastener::Fastener;
use crate::model::Joint;

/// Average roughness height Rz of the surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Roughness {
    /// Rz below 10 micrometres.
    Fine,
    /// Rz from 10 to below 40 micrometres.
    Medium,
    /// Rz from 40 to below 160 micrometres.
    Coarse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Loading {
    /// Tension or compression.
    Axial,
    Shear,
}

impl Roughness {
    pub const ALL: [Roughness; 3] = [Roughness::Fine, Roughness::Medium, Roughness::Coarse];
}

impl Loading {
    pub const ALL: [Loading; 2] = [Loading::Axial, Loading::Shear];
}

const MM_PER_MICROMETRE: f64 = 0.001;

/// Embedding in the thread, per head or nut bearing surface and per inner
/// interface in micrometres.
fn shares(roughness: Roughness, loading: Loading) -> [f64; 3] {
    match (roughness, loading) {
        (Roughness::Fine, Loading::Axial) => [3.0, 2.5, 1.5],
        (Roughness::Fine, Loading::Shear) => [3.0, 3.0, 2.0],
        (Roughness::Medium, Loading::Axial) => [3.0, 3.0, 2.0],
        (Roughness::Medium, Loading::Shear) => [3.0, 4.5, 2.5],
        (Roughness::Coarse, Loading::Axial) => [3.0, 4.0, 3.0],
        (Roughness::Coarse, Loading::Shear) => [3.0, 6.5, 3.5],
    }
}

/// Number of bearing surfaces of head and nut and of inner interfaces at a
/// bolting point of the type `fastener`. Every washer turns one bearing
/// surface into a further inner interface.
pub fn surfaces(joint: &Joint, fastener: &Fastener) -> [usize; 2] {
    let kind = joint.assembly.joint_kind;
    let bearings = match kind {
        JointKind::Through => 2,
        JointKind::Tapped => 1,
    };
    let between_bodies = joint.bodies.len().saturating_sub(1);
    [bearings, between_bodies + fastener.washers(kind).count()]
}

/// Guide value of the amount of embedding f_Z in mm at a bolting point of
/// the type `fastener`.
pub fn guide(joint: &Joint, fastener: &Fastener, roughness: Roughness, loading: Loading) -> f64 {
    let [thread, bearing, inner] = shares(roughness, loading);
    let [bearings, interfaces] = surfaces(joint, fastener);
    (thread + bearing * bearings as f64 + inner * interfaces as f64) * MM_PER_MICROMETRE
}
