// BoltJointCheck - crates/bjc-core/src/hot_body.rs
// Strengths of the clamped bodies and washers at their operating temperature.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The strengths of VDI 2230 Blatt 1:2015-11, Table A9, hold at room
//! temperature only; the guideline asks to take their dependence on the
//! temperature into account and gives no values for it. Above `ROOM_LIMIT`,
//! the upper end of the range that DIN EN ISO 898-1:2013-05, section 1,
//! tests in, a check in service therefore needs a strength that the user
//! states with its source. Without one the check stays unproven.
//!
//! The 0.2 % proof stress is the exception: for the materials that Table A9
//! and DIN EN 10269:2014-02 both list it follows from the standard. Below
//! room temperature the strengths of metals do not drop, so those of room
//! temperature hold.

use serde::{Deserialize, Serialize};

use crate::assembly::StrengthClass;
use crate::data::{hot_strength, materials, strength};
use crate::model::{Body, Joint};

/// Highest temperature in degC that counts as room temperature.
pub const ROOM_LIMIT: f64 = 35.0;
/// Diameter in mm for which the rows of the standard are read; those of the
/// materials below hold for every diameter.
const ANY_DIAMETER: f64 = 12.0;

/// Materials that Table A9 and DIN EN 10269 both list: material number and
/// the row of the standard.
const LISTED: [(&str, StrengthClass); 4] = [
    ("1.4301", StrengthClass::X5CrNi),
    ("1.4401", StrengthClass::X5CrNiMo),
    ("1.4980", StrengthClass::X6NiCrTi),
    ("2.4952", StrengthClass::NiCr20TiAl),
];

/// True where the strengths at room temperature no longer hold.
pub fn is_hot(temperature: f64) -> bool {
    temperature > ROOM_LIMIT
}

/// Strengths in N/mm^2 at the operating temperature as the user states
/// them, each none while it is not known, and where they come from.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HotStrength {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_pressure: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tensile_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shear_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_stress: Option<f64>,
    /// Highest temperature in degC for which the values hold; a strength
    /// known at a higher temperature is on the safe side at a lower one.
    pub up_to: f64,
    /// Data sheet, test report or standard, in the words of the user.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub source: String,
}

impl HotStrength {
    pub fn is_empty(&self) -> bool {
        *self == HotStrength::default()
    }

    pub fn stated(&self) -> bool {
        self.values().iter().any(Option::is_some)
    }

    /// The stated values in the order of the fields.
    pub fn values(&self) -> [Option<f64>; 4] {
        [
            self.limit_pressure,
            self.tensile_strength,
            self.shear_strength,
            self.proof_stress,
        ]
    }
}

/// The checks in service that read a strength of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Needed {
    /// Head or nut bears on the body: p_G.
    pub pressure: bool,
    /// The body holds the internal thread: R_m and tau_B.
    pub thread: bool,
    /// The bolt can press on its hole wall: R_p0,2.
    pub wall: bool,
}

/// Whether a load pushes along the interface or turns about its normal.
fn transverse(joint: &Joint) -> bool {
    let mut loads = joint.loads.iter();
    loads.any(|load| load.force[0] != 0.0 || load.force[2] != 0.0 || load.moment[1] != 0.0)
}

/// What the checks read of the body `index`.
pub fn needed(joint: &Joint, index: usize) -> Needed {
    let nut = joint.assembly.has_nut();
    let thread = index == 0 && !nut;
    Needed {
        pressure: index + 1 == joint.bodies.len() || (index == 0 && nut),
        thread,
        wall: !thread && transverse(joint),
    }
}

impl Body {
    /// The row of the standard for the material; none for one it does not
    /// list.
    fn listed(&self) -> Option<StrengthClass> {
        let number = materials::number_of(&self.material.name)?;
        let row = LISTED.iter().find(|(listed, _)| *listed == number);
        row.map(|(_, class)| *class)
    }

    /// The stated strengths, as far as they hold at the operating
    /// temperature.
    fn stated(&self) -> Option<&HotStrength> {
        Some(&self.hot).filter(|hot| hot.up_to >= self.temperature)
    }

    /// p_G in service: that of room temperature, the stated one, or none.
    pub fn working_limit_pressure(&self) -> Option<f64> {
        match is_hot(self.temperature) {
            true => self.stated()?.limit_pressure,
            false => Some(self.material.limit_pressure),
        }
    }

    /// R_m and tau_B in service, or none.
    pub fn working_thread_strength(&self) -> Option<[f64; 2]> {
        let material = &self.material;
        match is_hot(self.temperature) {
            true => {
                let hot = self.stated()?;
                Some([hot.tensile_strength?, hot.shear_strength?])
            }
            false => Some([material.tensile_strength, material.shear_strength]),
        }
    }

    /// R_p0,2 in service: that of room temperature, the stated one, that of
    /// the standard, or none.
    pub fn working_proof_stress(&self) -> Option<f64> {
        match is_hot(self.temperature) {
            true => {
                let stated = self.stated().and_then(|hot| hot.proof_stress);
                stated.or(self.derived_hot_proof_stress())
            }
            false => self.material.known_proof_stress(),
        }
    }

    /// R_p0,2/T of DIN EN 10269, at most the value at room temperature.
    pub fn derived_hot_proof_stress(&self) -> Option<f64> {
        let cold = self.material.known_proof_stress()?;
        let class = self.listed()?;
        let hot = hot_strength::hot_proof_stress(class, ANY_DIAMETER, self.temperature)?;
        Some(hot.min(cold))
    }

    /// Estimate of p_G in service: it drops as far as the proof stress does.
    /// No standard states this relation, so no check uses the value.
    pub fn estimated_limit_pressure(&self) -> Option<f64> {
        let share = match self.stated().and_then(|hot| hot.proof_stress) {
            Some(stated) => stated / self.material.known_proof_stress()?,
            None => {
                let class = self.listed()?;
                let hot = hot_strength::hot_proof_stress(class, ANY_DIAMETER, self.temperature)?;
                hot / strength::proof_stress(class, ANY_DIAMETER)
            }
        };
        Some(share.min(1.0) * self.material.limit_pressure)
    }
}
