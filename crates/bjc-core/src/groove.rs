// BoltJointCheck - crates/bjc-core/src/groove.rs
// Ring groove for an O-ring in the upper face of a body, at the interface with the body above.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The groove is an annular recess with a flat floor and vertical walls,
//! centred on the outline of its body. It lies in the upper face of the
//! body, which is the interface with the next body of the stack; the body
//! above bridges it without contact. Only the FE model represents it.
//! The compressed O-ring presses the groove floor and the body above apart
//! with a force per length of the centre line: a constant entered value,
//! or with an O-ring of DIN ISO 3601 a force that follows the squeeze of
//! its cord (see `oring`).

use serde::{Deserialize, Serialize};

use crate::model::{Body, ShapeKind};
use crate::oring::{ORing, RingForce};

/// Share of the smaller extent of the body that a new groove takes as its
/// mean diameter.
const DIAMETER_SHARE: f64 = 0.5;
/// Width and depth of a new groove in mm, a groove for an O-ring of
/// 3.53 mm cord.
const START_WIDTH: f64 = 4.8;
const START_DEPTH: f64 = 2.7;
/// Largest share of the body thickness that a new groove takes as depth.
const DEPTH_SHARE: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Groove {
    /// Diameter of the centre line of the groove.
    pub diameter: f64,
    /// Radial width between inner and outer wall.
    pub width: f64,
    /// Depth below the upper face of the body.
    pub depth: f64,
    /// Force of the compressed O-ring per length of the centre line in N/mm.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub force: f64,
    /// O-ring of DIN ISO 3601 in the groove.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ring: Option<ORing>,
}

/// How the ring force of a groove follows the gap at the groove.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SealLaw {
    /// No force.
    None,
    /// Constant force per length in N/mm.
    Constant(f64),
    /// Force per length of a cord of diameter `cord` with Young's modulus
    /// `modulus`, see `oring::line_force`.
    Cord { modulus: f64, cord: f64 },
}

fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

impl Groove {
    /// Radius of the inner wall.
    pub fn inner(&self) -> f64 {
        (self.diameter - self.width) / 2.0
    }

    /// Radius of the outer wall.
    pub fn outer(&self) -> f64 {
        (self.diameter + self.width) / 2.0
    }

    /// Area of the groove opening in the interface.
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.diameter * self.width
    }

    /// Length of the centre line.
    pub fn length(&self) -> f64 {
        std::f64::consts::PI * self.diameter
    }

    /// Force of the O-ring along the whole centre line in N for a
    /// constant force per length.
    pub fn total_force(&self) -> f64 {
        self.force * self.length()
    }

    /// How the ring force follows the gap.
    pub fn law(&self) -> SealLaw {
        let cord = self.ring.filter(|ring| ring.force == RingForce::Hardness);
        if let Some((ring, size)) = cord.and_then(|ring| Some((ring, ring.ring()?))) {
            return SealLaw::Cord {
                modulus: ring.modulus(),
                cord: size.d2,
            };
        }
        if self.force > 0.0 {
            SealLaw::Constant(self.force)
        } else {
            SealLaw::None
        }
    }

    /// Takes the sizes of the norm for its ring unless the groove keeps its
    /// own sizes.
    pub fn fit(&mut self) {
        let Some(ring) = self.ring.filter(|ring| !ring.own_sizes) else {
            return;
        };
        if let Some(sizes) = ring.groove() {
            self.diameter = sizes.diameter;
            self.width = sizes.width;
            self.depth = sizes.depth;
        }
    }

    /// Diameter of the wall the ring rests at under its pressure.
    pub fn rest_wall(&self) -> Option<f64> {
        let ring = self.ring?;
        Some(match ring.pressure {
            crate::oring::Pressure::Inside => self.diameter + self.width,
            crate::oring::Pressure::Outside => self.diameter - self.width,
        })
    }

    /// A groove that fits the body: half its smaller extent as mean
    /// diameter, between bore and outline on a ring.
    pub fn standard(body: &Body) -> Groove {
        let diameter = match body.shape {
            ShapeKind::Rectangle => DIAMETER_SHARE * body.size_a.min(body.size_b),
            ShapeKind::Disc => DIAMETER_SHARE * body.size_a,
            ShapeKind::Ring => (body.size_a + body.size_b) / 2.0,
        };
        Groove {
            diameter,
            width: START_WIDTH,
            depth: START_DEPTH.min(DEPTH_SHARE * body.thickness),
            force: 0.0,
            ring: None,
        }
    }
}
