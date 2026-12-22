// BoltJointCheck - crates/bjc-core/src/countersunk.rs
// Countersunk head in a conical countersink of the uppermost body.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The head cone bears on the cone of the countersink. The bearing ring
//! runs from the inner diameter D_i, the larger one of the hole d_h and
//! the transition D_a of the head, out to the smallest actual head
//! diameter d_k, at most the countersink diameter d_2. Depths count from
//! the surface of the uppermost body downwards; the cone of the
//! countersink runs from d_2 at the surface down to the hole.
//!
//! VDI 2230 Blatt 1:2015-11 has no rules for countersunk heads. The values
//! here rest on these assumptions: the substitutional bearing diameter d_W
//! of the deformation body and the friction diameter are the mean
//! diameter of the bearing ring, and the clamp length starts at the depth
//! where the cone has that diameter.

use serde::{Deserialize, Serialize};

use crate::assembly::HeadKind;
use crate::data::countersunk as table;
use crate::fastener::Fastener;

/// The finite element mesh reshapes the body around the countersink out
/// to the countersink radius plus this share of the width of the cone.
pub const ZONE_SHARE: f64 = 0.75;

/// Sizes of the head and of the countersink in mm, the angle in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Countersunk {
    /// Head diameter d_k theoretical max.: the sharp cone at the top face.
    pub head_theoretical: f64,
    /// Actual head diameter d_k at the rounded edge, largest value.
    pub head_max: f64,
    /// Actual head diameter d_k, smallest value.
    pub head_min: f64,
    /// Head height k max.
    pub head_height: f64,
    /// Diameter D_a of the transition from head to shank, largest value.
    pub transition: f64,
    /// Diameter d_2 of the countersink at the surface of the body.
    pub sink_diameter: f64,
    /// Countersink depth t_1 of the standard.
    pub sink_depth: f64,
    /// Included angle of head and countersink.
    pub angle: f64,
}

impl Countersunk {
    /// Head of ISO 10642 in the countersink form F of DIN 74-1 for the
    /// nominal diameter `d`, if the tables hold it.
    pub fn standard(d: f64) -> Option<Countersunk> {
        let [theoretical, head_max, head_min, height, transition] = table::head(d)?;
        let [_, sink_diameter, sink_depth] = table::countersink(d)?;
        Some(Countersunk {
            head_theoretical: theoretical,
            head_max,
            head_min,
            head_height: height,
            transition,
            sink_diameter,
            sink_depth,
            angle: table::ANGLE,
        })
    }

    /// Cone of the countersink over the hole diameter `hole`.
    pub fn cone(&self, hole: f64) -> Cone {
        let half = self.angle.to_radians() / 2.0;
        let top = self.sink_diameter / 2.0;
        Cone {
            tangent: half.tan(),
            sine: half.sin(),
            top,
            bottom: hole / 2.0,
            inner: hole.max(self.transition),
            outer: self.head_min.min(self.sink_diameter),
            head_top: (top - self.head_theoretical / 2.0) / half.tan(),
        }
    }
}

/// Cone of a countersink with its bearing ring. Lengths in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone {
    /// Tangent of half the angle.
    pub tangent: f64,
    /// Sine of half the angle.
    pub sine: f64,
    /// Radius at the surface.
    pub top: f64,
    /// Radius of the hole, where the cone ends.
    pub bottom: f64,
    /// Inner diameter D_i of the bearing ring.
    pub inner: f64,
    /// Outer diameter of the bearing ring.
    pub outer: f64,
    /// Depth of the top face of the head; negative when it stands out.
    pub head_top: f64,
}

impl Cone {
    /// Depth at which the cone has the diameter.
    pub fn depth_at(&self, diameter: f64) -> f64 {
        (self.top - diameter / 2.0) / self.tangent
    }

    /// Radius of the cone at the depth.
    pub fn radius_at(&self, depth: f64) -> f64 {
        self.top - depth * self.tangent
    }

    /// Depth of the bottom of the cone at the hole.
    pub fn depth(&self) -> f64 {
        self.depth_at(2.0 * self.bottom)
    }

    /// Depths of the outer and the inner edge of the bearing ring.
    pub fn bearing_depths(&self) -> [f64; 2] {
        [self.depth_at(self.outer), self.depth_at(self.inner)]
    }

    /// Mean diameter of the bearing ring: substitutional bearing diameter
    /// d_W of the deformation body and friction diameter D_Km.
    pub fn bearing_diameter(&self) -> f64 {
        (self.inner + self.outer) / 2.0
    }

    /// Depth at which the clamp length starts.
    pub fn bearing_depth(&self) -> f64 {
        self.depth_at(self.bearing_diameter())
    }

    /// Bearing area projected on the plane across the axis,
    /// pi/4 (d_k^2 - D_i^2).
    pub fn projected_area(&self) -> f64 {
        std::f64::consts::PI / 4.0 * (self.outer.powi(2) - self.inner.powi(2))
    }

    /// Factor 1 / sin(alpha / 2) on the friction coefficient under the head:
    /// the normal force on the cone exceeds the axial force by it.
    pub fn friction_factor(&self) -> f64 {
        1.0 / self.sine
    }

    /// Volume that the countersink takes from the body beyond the hole:
    /// the frustum from the surface to the bottom of the cone less the
    /// cylinder of the hole over the same depth.
    pub fn removed_volume(&self) -> f64 {
        let [top, bottom] = [self.top, self.bottom];
        let depth = self.depth();
        let frustum =
            std::f64::consts::PI * depth / 3.0 * (top * top + top * bottom + bottom * bottom);
        frustum - std::f64::consts::PI * bottom * bottom * depth
    }

    /// Radius out to which the finite element mesh reshapes the body.
    pub fn zone(&self) -> f64 {
        self.top + ZONE_SHARE * (self.top - self.bottom)
    }
}

impl Fastener {
    /// Cone of the countersink of a countersunk head with its sizes.
    pub fn cone(&self) -> Option<Cone> {
        if self.head_kind != HeadKind::Countersunk {
            return None;
        }
        self.countersunk.map(|head| head.cone(self.hole_diameter))
    }

    /// Bearing diameter d_W of the head; the substitutional one in a
    /// countersink.
    pub fn bearing_diameter(&self) -> f64 {
        self.cone()
            .map_or(self.head_diameter, |cone| cone.bearing_diameter())
    }

    /// Depth below the surface of the uppermost body at which the clamp
    /// length starts: in a countersink or on the floor of a counterbore.
    pub fn sunk_depth(&self) -> f64 {
        match self.cone() {
            Some(cone) => cone.bearing_depth(),
            None => self.counterbore.map_or(0.0, |bore| bore.depth),
        }
    }

    /// Length of the bolt below the plane where the clamp length starts.
    /// The nominal length of a countersunk screw includes the head.
    pub fn length_below_bearing(&self) -> f64 {
        let head = self
            .cone()
            .map_or(0.0, |cone| cone.bearing_depth() - cone.head_top);
        self.bolt_length - head
    }
}
