// BoltJointCheck - crates/bjc-core/src/shank.rs
// Sections of the shank of a bolt: waist, centring collar, plain shank and bore.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, 5.1.1.1, Eq. (19) to (21), and the
//! waisted bolt of example B4.
//!
//! The shank between the head and the free thread has the length l_1 of
//! the type. Its sections, from the head downwards, are the cylinders the
//! type lists, such as the waist d_T or a centring collar, and the plain
//! shank of the nominal diameter d, or of the fitted diameter d_P, over the
//! rest of l_1. Each section is a piece of its own in the resilience of the
//! bolt, Eq. (19). The smallest cross-section A_0 of shank and thread, with
//! its diameter d_0, carries the assembly preload, (R7/2), and the
//! stresses of R8.
//!
//! A hollow bolt has the bore d_b through head, shank and thread, example
//! B3: every cross-section of the bolt loses pi/4 d_b^2.

use serde::{Deserialize, Serialize};

use crate::calc::single::equations::{
    hollow_polar_modulus, plastic_diameter, plastic_polar_modulus,
};
use crate::data::thread::{circle_area, Thread};
use crate::fastener::Fastener;

/// Most sections a type can list.
pub const MAX_SECTIONS: usize = 4;

/// One cylindrical section of the shank. Lengths in mm.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShankSection {
    pub length: f64,
    pub diameter: f64,
}

/// A cross-section of the bolt: the circle of the diameter d less the bore
/// d_b of a hollow bolt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossSection {
    pub diameter: f64,
    pub bore: f64,
}

impl CrossSection {
    pub fn area(&self) -> f64 {
        circle_area(self.diameter) - circle_area(self.bore)
    }

    /// The diameter d_0 of (R7/2): d, or the plastic diameter of a tube.
    pub fn plastic_diameter(&self) -> f64 {
        plastic_diameter(self.diameter, self.bore)
    }

    /// Polar section modulus W_P of (R8/3).
    pub fn polar_modulus(&self) -> f64 {
        hollow_polar_modulus(self.diameter, self.bore)
    }

    /// Section modulus W_b against bending, Eq. (149): half of W_P.
    pub fn bending_modulus(&self) -> f64 {
        self.polar_modulus() / 2.0
    }

    /// Plastic polar section modulus W_Ppl, Eq. (162).
    pub fn plastic_polar_modulus(&self) -> f64 {
        plastic_polar_modulus(self.diameter, self.bore)
    }
}

impl Fastener {
    /// Bore d_b of a hollow bolt; zero for a solid one.
    pub fn bore_diameter(&self) -> f64 {
        self.bore.unwrap_or(0.0)
    }

    /// Inner diameter D_Ki of a bearing surface on a clamped part: the
    /// larger one of the hole d_h and its chamfer d_ha, Eq. (129).
    pub fn bearing_inner(&self) -> f64 {
        self.hole_diameter.max(self.chamfer.unwrap_or(0.0))
    }

    /// Mean friction radius r_a of the interface for a torque about the
    /// bolt axis, (R2/1): the value of the type, or the derived one.
    pub fn friction_radius_with(&self, outer: f64) -> f64 {
        self.friction_radius
            .unwrap_or_else(|| self.derived_friction_radius(outer))
    }

    /// (D_A + d_h) / 4, the middle of the ring between the hole and the
    /// outside diameter `outer` at the interface.
    pub fn derived_friction_radius(&self, outer: f64) -> f64 {
        (outer + self.hole_diameter) / 4.0
    }

    /// Length of the plain shank under the listed sections.
    pub fn plain_shank_length(&self) -> f64 {
        let listed: f64 = self.shank_sections.iter().map(|s| s.length).sum();
        self.shank_length - listed
    }

    /// The sections of the shank from the head downwards: the listed ones,
    /// then the plain shank, if it has a length.
    pub fn shank(&self) -> Vec<ShankSection> {
        let mut found = self.shank_sections.clone();
        let plain = self.plain_shank_length();
        if plain > 0.0 {
            found.push(ShankSection {
                length: plain,
                diameter: self.shank_diameter(),
            });
        }
        found
    }

    /// Diameter of the shank at the depth `depth` under the head bearing
    /// surface; none below the shank.
    pub fn shank_diameter_at(&self, depth: f64) -> Option<f64> {
        let mut end = 0.0;
        for section in self.shank() {
            end += section.length;
            if depth < end {
                return Some(section.diameter);
            }
        }
        None
    }

    /// The stress cross-section A_S of the thread less the bore.
    pub fn thread_section(&self, thread: &Thread) -> CrossSection {
        CrossSection {
            diameter: thread.stress_diameter(),
            bore: self.bore_diameter(),
        }
    }

    /// Smallest cross-section A_0 of shank and thread with its diameter
    /// d_0: the stress cross-section A_S, or a listed section of the shank
    /// that is smaller, each less the bore.
    pub fn smallest_section(&self, thread: &Thread) -> CrossSection {
        let bore = self.bore_diameter();
        let listed = self.shank_sections.iter().map(|s| s.diameter);
        let diameter = listed.fold(thread.stress_diameter(), f64::min);
        CrossSection { diameter, bore }
    }
}
