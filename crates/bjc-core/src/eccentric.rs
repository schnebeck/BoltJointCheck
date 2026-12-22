// BoltJointCheck - crates/bjc-core/src/eccentric.rs
// Eccentric clamping and loading of the bolting points of one fastener type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The values describe one bolting point in the plane through the bolt
//! axis and the line of action of the axial working load (VDI 2230
//! Blatt 1:2015-11, Figure 25). All distances are measured from the bolt
//! axis, which is where they are read off a drawing. A value left empty is
//! taken from the joint: on a bolt circle concentric with round bodies the
//! interface runs radially, its edges are the inner and outer edge of the
//! bodies, the breadth is the pitch of the circle and the load runs in the
//! middle of the wall of a hollow structure on a body.

use serde::{Deserialize, Serialize};

fn is_false(value: &bool) -> bool {
    !*value
}

/// Eccentric clamping and loading of a fastener type. Lengths in mm.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eccentric {
    /// Distance from the bolt axis to the line of action of the axial
    /// working load. The load lies on the side of `edge_load`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_distance: Option<f64>,
    /// On a bolt circle: the load lies outside the circle; inside otherwise.
    #[serde(default, skip_serializing_if = "is_false")]
    pub load_outside: bool,
    /// Distance from the bolt axis to the edge of the interface on the side
    /// of the load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge_load: Option<f64>,
    /// Distance from the bolt axis to the edge of the interface on the
    /// other side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge_far: Option<f64>,
    /// Breadth b of the interface across the plane of the load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breadth: Option<f64>,
    /// Eccentricity s_sym of the clamping, signed as in Table 4 of the
    /// guideline; none for the middle of the interface as axis 0-0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<f64>,
    /// Bearing area A_D of the interface; none for b c_T less the hole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<f64>,
    /// Second moment of area I_BT of the interface; none for b c_T^3 / 12.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inertia: Option<f64>,
    /// Working moment M_B at each bolting point in N mm, in the plane of
    /// the load; positive where it opens the interface at the edge on the
    /// side of the load, like F_A on its line of action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moment: Option<f64>,
}

impl Eccentric {
    /// M_B in N mm; zero without one.
    pub fn working_moment(&self) -> f64 {
        self.moment.unwrap_or(0.0)
    }
}
