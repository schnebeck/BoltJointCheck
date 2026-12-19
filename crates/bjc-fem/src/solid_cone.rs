// BoltJointCheck - crates/bjc-fem/src/solid_cone.rs
// The countersunk head of a solid bolt: a cone that fits its countersink.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A countersunk head is the cone of its countersink from the inner edge
//! of the bearing ring up to the top face of the head. The layers of the
//! head fill all rings of the plan, and the rings outside the shank move
//! radially onto the cone: a ring at the radius r goes to r_s + (r - r_s)
//! (c(y) - r_s) / (R - r_s), with the shank radius r_s, the radius of the
//! outermost ring R and the radius of the cone c(y) at the height y. The
//! mapping is continuous and keeps the order of the rings, and mid-side
//! nodes take the curved form of the cone. Under the head a flat ring
//! from the shank to the inner edge of the bearing ring stays free of the
//! plate, which lies outside the cone there.
//!
//! The clamp length starts where the cone has the bearing diameter d_W;
//! the head bearing is the band of the cone between the edges of the
//! bearing ring, as on the plate.

use bjc_core::countersunk::Cone;

/// Share of the shank radius within which a node lies on the cone.
const BAND: f64 = 1e-6;

/// The cone of a countersunk head in the outline of a solid bolt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadCone {
    pub cone: Cone,
    /// Height of the top face of the uppermost plate.
    pub top: f64,
    /// Radius of the shank; rings within it keep their place.
    pub shank: f64,
}

impl HeadCone {
    /// Radius of the cone at the height.
    pub fn radius(&self, height: f64) -> f64 {
        self.cone.radius_at(self.top - height)
    }

    /// Height of the bottom of the head, the inner edge of the bearing ring.
    pub fn under(&self) -> f64 {
        self.top - self.cone.bearing_depths()[1]
    }

    /// Height of the outer edge of the bearing ring.
    pub fn rim(&self) -> f64 {
        self.top - self.cone.bearing_depths()[0]
    }

    /// Height where the cone has the bearing diameter d_W: the start of
    /// the clamp length.
    pub fn seat(&self) -> f64 {
        self.top - self.cone.bearing_depth()
    }

    /// Height of the top face of the head.
    pub fn crown(&self) -> f64 {
        self.top - self.cone.head_top
    }

    /// Radius of the outermost ring: the cone at the top face of the head.
    pub fn outer(&self) -> f64 {
        self.radius(self.crown())
    }

    /// Radius of a node of the ring `radius` at the height.
    pub fn mapped(&self, radius: f64, height: f64) -> f64 {
        let tolerance = BAND * self.shank;
        if height < self.under() - tolerance || radius <= self.shank {
            return radius;
        }
        let share = (radius - self.shank) / (self.outer() - self.shank);
        self.shank + share * (self.radius(height) - self.shank)
    }

    /// Whether a node at the radius and the height lies on the bearing
    /// band of the cone.
    pub fn bears(&self, radius: f64, height: f64) -> bool {
        let tolerance = BAND * self.shank.max(1.0);
        let within = height >= self.under() - tolerance && height <= self.rim() + tolerance;
        within && radius >= self.radius(height) - 1e3 * tolerance
    }
}
