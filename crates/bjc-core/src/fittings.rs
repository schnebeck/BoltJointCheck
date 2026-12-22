// BoltJointCheck - crates/bjc-core/src/fittings.rs
// Nut and washers of a bolting point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::assembly::StrengthClass;
use crate::data::parts;
use crate::data::strength::nominal_tensile_strength;
use crate::hot_body::is_hot;

/// Proportions of a washer whose size the standard does not list, over d.
const PLAIN_INNER: f64 = 1.1;
const PLAIN_OUTER: f64 = 2.0;
const PLAIN_THICKNESS: f64 = 0.2;
/// Young's modulus of a steel washer in N/mm^2.
pub const WASHER_MODULUS: f64 = 205_000.0;

/// Plain washer under the head or under the nut.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Washer {
    /// Hole diameter d_1.
    pub inner: f64,
    /// Outside diameter d_2.
    pub outer: f64,
    /// Thickness h_S.
    pub thickness: f64,
    /// Limiting surface pressure p_G of the washer.
    pub limit_pressure: f64,
    /// Young's modulus of the washer.
    pub modulus: f64,
    /// Limiting surface pressure at the operating temperature of the bolt;
    /// none while it is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit_pressure_hot: Option<f64>,
}

impl Washer {
    /// Washer of the standard for the nominal diameter `d`; a size the
    /// standard does not list gets the usual proportions.
    pub fn for_size(d: f64, limit_pressure: f64) -> Washer {
        let plain = [PLAIN_INNER * d, PLAIN_OUTER * d, PLAIN_THICKNESS * d];
        let [inner, outer, thickness] = parts::washer(d).unwrap_or(plain);
        Washer {
            inner,
            outer,
            thickness,
            limit_pressure,
            modulus: WASHER_MODULUS,
            limit_pressure_hot: None,
        }
    }

    /// p_G in service of a washer that has the temperature of its bolt.
    pub fn working_limit_pressure(&self, temperature: f64) -> Option<f64> {
        match is_hot(temperature) {
            true => self.limit_pressure_hot,
            false => Some(self.limit_pressure),
        }
    }

    pub fn usable(&self) -> bool {
        let sizes = self.inner > 0.0 && self.outer > self.inner && self.thickness > 0.0;
        let hot = self.limit_pressure_hot.is_none_or(|value| value > 0.0);
        sizes && self.limit_pressure > 0.0 && self.modulus > 0.0 && hot
    }
}

/// Property class of the nut according to DIN EN ISO 898-2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NutClass {
    #[serde(rename = "8")]
    Class8,
    #[serde(rename = "10")]
    Class10,
    #[serde(rename = "12")]
    Class12,
}

impl NutClass {
    pub const ALL: [NutClass; 3] = [NutClass::Class8, NutClass::Class10, NutClass::Class12];

    /// Designation of the class as written in the standard.
    pub fn designation(self) -> &'static str {
        match self {
            NutClass::Class8 => "8",
            NutClass::Class10 => "10",
            NutClass::Class12 => "12",
        }
    }

    fn level(self) -> u8 {
        match self {
            NutClass::Class8 => 8,
            NutClass::Class10 => 10,
            NutClass::Class12 => 12,
        }
    }

    /// The lowest class that carries the full load of a bolt of `strength`.
    /// Nuts of the classes 8, 10 and 12 are made for bolts 8.8, 10.9 and
    /// 12.9, so each carries every bolt with a tensile strength up to that
    /// of its class.
    pub fn matching(strength: StrengthClass) -> NutClass {
        let tensile = nominal_tensile_strength(strength);
        let enough = |class: StrengthClass| tensile <= nominal_tensile_strength(class);
        if enough(StrengthClass::Class88) {
            NutClass::Class8
        } else if enough(StrengthClass::Class109) {
            NutClass::Class10
        } else {
            NutClass::Class12
        }
    }
}

/// Standard hexagon nut of a through-bolt joint.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nut {
    pub class: NutClass,
    /// Outside diameter d_W of the bearing surface of the nut.
    pub bearing_diameter: f64,
}

impl Nut {
    /// A standard nut of regular height carries the full load of the bolt if
    /// its class is at least the class of the bolt, VDI 2230 Blatt 1, 5.5.5.
    pub fn carries(&self, strength: StrengthClass) -> bool {
        self.class.level() >= NutClass::matching(strength).level()
    }
}

/// The part that the tightening tool turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Turned {
    Head,
    Nut,
}

impl Turned {
    pub const ALL: [Turned; 2] = [Turned::Head, Turned::Nut];
}
