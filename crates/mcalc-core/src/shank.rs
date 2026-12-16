// MCalc - crates/mcalc-core/src/shank.rs
// Sections of the shank of a bolt: waist, centring collar and plain shank.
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

use serde::{Deserialize, Serialize};

use crate::data::thread::{circle_area, Thread};
use crate::fastener::Fastener;

/// Most sections a type can list.
pub const MAX_SECTIONS: usize = 4;

/// One cylindrical section of the shank. Lengths in mm.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShankSection {
    pub length: f64,
    pub diameter: f64,
}

impl Fastener {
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

    /// Smallest cross-section [d_0, A_0] of shank and thread: the stress
    /// cross-section A_S, or a listed section of the shank that is smaller.
    pub fn smallest_section(&self, thread: &Thread) -> [f64; 2] {
        let stress = [thread.stress_diameter(), thread.stress_area()];
        let listed = self.shank_sections.iter().map(|s| s.diameter);
        listed.fold(stress, |smallest, diameter| {
            let area = circle_area(diameter);
            if area < smallest[1] {
                [diameter, area]
            } else {
                smallest
            }
        })
    }
}
