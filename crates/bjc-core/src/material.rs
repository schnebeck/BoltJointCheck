// BoltJointCheck - crates/bjc-core/src/material.rs
// Material of a clamped body: the values the single-bolt verification needs.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

/// Stresses in N/mm^2. Every body carries its own values, so a change of
/// one body never reaches another one. A project file may leave out the
/// proof stress and the expansion coefficient: they come from the material
/// table when it knows the name, otherwise they stay at `NOT_GIVEN` and
/// the checks that need them are left out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "StoredMaterial")]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub name: String,
    /// Young's modulus E_P.
    pub modulus: f64,
    /// Limiting surface pressure p_G.
    pub limit_pressure: f64,
    /// Tensile strength R_m; decides the thread engagement in the body with
    /// the internal thread.
    pub tensile_strength: f64,
    /// Shear strength tau_B.
    pub shear_strength: f64,
    /// Minimum 0.2 % proof stress R_p0,2min; limits the bearing pressure
    /// of a bolt on the hole wall, Eq. (222).
    pub proof_stress: f64,
    /// Coefficient of thermal expansion alpha_T in 10^-6 / K between
    /// 20 degC and 100 degC.
    pub expansion: f64,
    /// Poisson's ratio nu; the finite element model of the body uses it.
    pub poisson: f64,
}

/// Poisson's ratio of steel, VDI 2230 Blatt 2:2014-12, 6.4.4 at
/// Eq. (47); it holds for a material that the table does not know.
pub const STEEL_POISSON: f64 = 0.3;

/// Value of an optional material property that is not known.
pub const NOT_GIVEN: f64 = 0.0;

/// Material as written in a project file; the optional properties may be
/// missing.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredMaterial {
    name: String,
    modulus: f64,
    limit_pressure: f64,
    tensile_strength: f64,
    shear_strength: f64,
    proof_stress: Option<f64>,
    expansion: Option<f64>,
    poisson: Option<f64>,
}

impl From<StoredMaterial> for Material {
    fn from(stored: StoredMaterial) -> Material {
        let listed = crate::data::materials::by_name(&stored.name);
        let from_table = |pick: fn(&Material) -> f64| listed.as_ref().map_or(NOT_GIVEN, pick);
        Material {
            proof_stress: stored
                .proof_stress
                .unwrap_or_else(|| from_table(|m| m.proof_stress)),
            expansion: stored
                .expansion
                .unwrap_or_else(|| from_table(|m| m.expansion)),
            poisson: stored
                .poisson
                .unwrap_or_else(|| listed.as_ref().map_or(STEEL_POISSON, |m| m.poisson)),
            name: stored.name,
            modulus: stored.modulus,
            limit_pressure: stored.limit_pressure,
            tensile_strength: stored.tensile_strength,
            shear_strength: stored.shear_strength,
        }
    }
}

impl Material {
    /// Unspecified steel with round values.
    pub fn steel() -> Material {
        Material {
            name: "Steel".to_string(),
            modulus: 205_000.0,
            limit_pressure: 700.0,
            tensile_strength: 500.0,
            shear_strength: 400.0,
            proof_stress: 300.0,
            expansion: 11.5,
            poisson: STEEL_POISSON,
        }
    }

    /// The required values are positive, Poisson's ratio lies from 0 to
    /// below 0.5; the optional ones are positive or `NOT_GIVEN`.
    pub fn usable(&self) -> bool {
        let required = [
            self.modulus,
            self.limit_pressure,
            self.tensile_strength,
            self.shear_strength,
        ];
        let optional = [self.proof_stress, self.expansion];
        let poisson = (0.0..0.5).contains(&self.poisson);
        let positive = required.iter().all(|value| *value > 0.0);
        positive && poisson && optional.iter().all(|value| *value >= 0.0)
    }

    /// The 0.2 % proof stress, if given.
    pub fn known_proof_stress(&self) -> Option<f64> {
        (self.proof_stress > 0.0).then_some(self.proof_stress)
    }

    /// The expansion coefficient, if given.
    pub fn known_expansion(&self) -> Option<f64> {
        (self.expansion > 0.0).then_some(self.expansion)
    }
}

impl Default for Material {
    fn default() -> Material {
        Material::steel()
    }
}
