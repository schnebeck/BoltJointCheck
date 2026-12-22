// BoltJointCheck - crates/bjc-core/src/shearing.rs
// How the bolts of a type carry a transverse load after slipping.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.5.6.2 with Eq. (214) and 5.5.6.3
//! with Eq. (222) and (223).
//!
//! A row of bolts in holes of the medium series of ISO 273 with large
//! position tolerances does not share the load evenly; the shearing load
//! drops by beta_1. A highly preloaded joint that keeps the distances e_0
//! to e_3 carries 2.5 times the bearing load of Eq. (222) on the hole
//! wall, half of that with an edge distance of only 1.5 d_h or as a
//! single-shear joint with one bolt.

use serde::{Deserialize, Serialize};

/// Bounds of beta_1, Eq. (214).
const SMALLEST_REDUCTION: f64 = 0.75;
const LARGEST_REDUCTION: f64 = 1.0;
/// Factor of the bearing load of Eq. (223) over Eq. (222).
pub const KEPT_DISTANCES_FACTOR: f64 = 2.5;

/// A row of bolts in the direction of the transverse load.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoltRow {
    /// Number n_S of bolts in the row.
    pub count: f64,
    /// Pitch e_1 between the bolts in mm.
    pub pitch: f64,
}

impl BoltRow {
    /// beta_1 = 1.075 - 0.005 n_S e_1 / d within 0.75 and 1, Eq. (214).
    pub fn reduction(&self, diameter: f64) -> f64 {
        let raw = 1.075 - 0.005 * self.count * self.pitch / diameter;
        raw.clamp(SMALLEST_REDUCTION, LARGEST_REDUCTION)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shearing {
    /// Holes of the medium series of ISO 273 with large position
    /// tolerances along a row of bolts; none for close holes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row: Option<BoltRow>,
    /// Highly preloaded with the distances e_0 to e_3 of 5.5.6.3 kept.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub distances_kept: bool,
    /// The edge distance in the direction of the load is only 1.5 d_h.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub short_edge: bool,
}

impl Shearing {
    pub fn is_default(&self) -> bool {
        *self == Shearing::default()
    }

    /// beta_1 of Eq. (214) for the nominal diameter `diameter`; 1 for
    /// close holes.
    pub fn reduction(&self, diameter: f64) -> f64 {
        self.row
            .map_or(LARGEST_REDUCTION, |row| row.reduction(diameter))
    }

    /// Factor on the bearing load h d_tau R_p0,2 of Eq. (222): 2.5 of Eq.
    /// (223) with the distances kept, half of it with a short edge or as
    /// a single-shear joint with one bolt (`single`).
    pub fn bearing_factor(&self, single: bool) -> f64 {
        if !self.distances_kept {
            return 1.0;
        }
        match self.short_edge || single {
            true => KEPT_DISTANCES_FACTOR / 2.0,
            false => KEPT_DISTANCES_FACTOR,
        }
    }
}
