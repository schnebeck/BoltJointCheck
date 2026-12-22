// BoltJointCheck - crates/bjc-core/src/fem_solid.rs
// Settings of the solid bolt in the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The solid bolt is model class III of VDI 2230 Blatt 2:2014-12,
//! 7.2.2.5: a substitute solid without thread whose free loaded thread
//! takes the core diameter d_3, whose engaged thread is joined directly to
//! the tapped body or the nut and whose head is a cylinder of the bearing
//! diameter d_W and the head height k.

use serde::{Deserialize, Serialize};

/// Diameter of the free loaded thread of the solid bolt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThreadDiameter {
    /// Core diameter d_3, Blatt 2, 7.2.2.5.
    #[default]
    Core,
    /// Diameter d_S of the stress cross section A_S.
    Stress,
    /// Nominal diameter d.
    Nominal,
}

impl ThreadDiameter {
    pub const ALL: [ThreadDiameter; 3] = [
        ThreadDiameter::Core,
        ThreadDiameter::Stress,
        ThreadDiameter::Nominal,
    ];
}

/// How head and nut hold on to their bearing rings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bearing {
    /// Joined to the ring: no lifting, no slipping.
    #[default]
    Bonded,
    /// Contact with the friction under the head mu_K.
    Contact,
}

impl Bearing {
    pub const ALL: [Bearing; 2] = [Bearing::Bonded, Bearing::Contact];
}

/// Settings of the solid bolt; every value has a default derived from the
/// fastener type and the mesh level.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct SolidSettings {
    #[serde(skip_serializing_if = "is_default")]
    pub thread: ThreadDiameter,
    #[serde(skip_serializing_if = "is_default")]
    pub bearing: Bearing,
    /// Head height in mm; without a value k of the product standard.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_height: Option<f64>,
    /// Elements around the circumference; without a value 8 on the coarse
    /// and 16 on the fine mesh level.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub divisions: Option<u32>,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

impl SolidSettings {
    pub fn is_default(&self) -> bool {
        *self == SolidSettings::default()
    }
}
