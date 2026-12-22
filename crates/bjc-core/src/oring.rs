// BoltJointCheck - crates/bjc-core/src/oring.rs
// O-ring in a ring groove of the interface: size, groove and force.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A ring of DIN ISO 3601-1 lies in a flange groove of DIN ISO 3601-2.
//! The size code gives the ring (d_1, d_2) and the groove wall it rests
//! at: under pressure from inside the ring is pushed outwards and rests at
//! the outer wall d_7, under pressure from outside at the inner wall d_8.
//! Width b_4 and depth h follow from the cord d_2 and the medium.
//!
//! The force of the squeezed cord per length of its centre line follows
//! Lindley's relation for a laterally unrestrained O-ring,
//! F/L = E d_2 (1.25 C^1.5 + 50 C^6), with the squeeze C = (d_2 - s)/d_2
//! for the gap s between groove floor and opposite face (P. B. Lindley,
//! Compression characteristics of laterally-unrestrained rubber O-rings,
//! J. Inst. Rubber Ind. 1 (1967) 209-213). Young's modulus E follows from
//! the Shore A hardness S by Gent's relation,
//! E = 0.0981 (56 + 7.62336 S) / (0.137505 (254 - 2.54 S)) N/mm^2
//! (A. N. Gent, On the relation between indentation hardness and Young's
//! modulus, Trans. Inst. Rubber Ind. 34 (1958) 46-57). Neither is part of
//! VDI 2230 or of the O-ring norms.

use serde::{Deserialize, Serialize};

use crate::data::oring::{CORDS, SIZES};

/// Shore A hardness of a new ring.
pub const HARDNESS: f64 = 70.0;
/// Range of the hardness in which Gent's relation holds.
pub const HARDNESS_RANGE: [f64; 2] = [30.0, 95.0];
/// Size code of a new ring: 3.53 mm cord.
pub const START_SIZE: u16 = 240;

/// Steps per millimetre of a derived groove size. The norm lists
/// hundredths; a sum of two of them keeps no rounding of the addition, so
/// the size reads in a project file as the norm gives it.
const SIZE_STEPS: f64 = 1.0e6;

fn in_steps(size: f64) -> f64 {
    (size * SIZE_STEPS).round() / SIZE_STEPS
}

/// Side of the pressure the ring seals against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pressure {
    #[default]
    Inside,
    Outside,
}

/// Medium the groove seals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Medium {
    #[default]
    Liquid,
    Gas,
}

/// How the ring force is found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RingForce {
    /// From the squeeze of the cord and the hardness of the ring.
    #[default]
    Hardness,
    /// A constant force per length entered for the groove.
    PerLength,
}

fn hardness_default() -> f64 {
    HARDNESS
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ORing {
    /// Size code of DIN ISO 3601-1, e.g. 240.
    pub size: u16,
    #[serde(default)]
    pub pressure: Pressure,
    #[serde(default)]
    pub medium: Medium,
    /// The groove keeps its own sizes in place of those of the norm.
    #[serde(default, skip_serializing_if = "is_false")]
    pub own_sizes: bool,
    #[serde(default)]
    pub force: RingForce,
    /// Hardness of the ring in Shore A.
    #[serde(default = "hardness_default")]
    pub hardness: f64,
}

/// A ring size of Table 7 with its groove diameters in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub code: u16,
    /// Outer groove diameter for pressure from inside.
    pub d7: f64,
    /// Inner groove diameter for pressure from outside.
    pub d8: f64,
    /// Inner diameter of the ring.
    pub d1: f64,
    /// Cord diameter of the ring.
    pub d2: f64,
}

/// Groove and squeeze values of one cord diameter in mm and as fractions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cord {
    pub d2: f64,
    pub width_liquid: f64,
    pub width_gas: f64,
    pub depth: f64,
    pub squeeze_min: f64,
    pub squeeze_max: f64,
    /// Tolerance of d_2, plus and minus.
    pub tolerance: f64,
}

/// All sizes of Table 7 in their order.
pub fn sizes() -> impl Iterator<Item = Size> {
    SIZES.iter().map(|(code, [d7, d8, d1, d2])| Size {
        code: *code,
        d7: *d7,
        d8: *d8,
        d1: *d1,
        d2: *d2,
    })
}

pub fn size(code: u16) -> Option<Size> {
    sizes().find(|size| size.code == code)
}

pub fn cord(d2: f64) -> Option<Cord> {
    let row = CORDS.iter().find(|row| (row[0] - d2).abs() < 1e-6)?;
    Some(Cord {
        d2: row[0],
        width_liquid: row[1],
        width_gas: row[2],
        depth: row[3],
        squeeze_min: row[4],
        squeeze_max: row[5],
        tolerance: row[6],
    })
}

/// Squeeze of a cord `d2` in a gap `gap` as a fraction of the cord.
pub fn squeeze(d2: f64, gap: f64) -> f64 {
    (d2 - gap) / d2
}

/// Share of the groove section `width` x `depth` the cord fills.
pub fn fill(d2: f64, width: f64, depth: f64) -> f64 {
    std::f64::consts::PI / 4.0 * d2 * d2 / (width * depth)
}

/// Young's modulus in N/mm^2 for a Shore A hardness, Gent's relation.
pub fn modulus(shore: f64) -> f64 {
    0.0981 * (56.0 + 7.62336 * shore) / (0.137505 * (254.0 - 2.54 * shore))
}

/// Force per length of the centre line in N/mm, Lindley's relation; no
/// force while the cord is not squeezed.
pub fn line_force(modulus: f64, d2: f64, squeeze: f64) -> f64 {
    if squeeze <= 0.0 {
        return 0.0;
    }
    modulus * d2 * (1.25 * squeeze.powf(1.5) + 50.0 * squeeze.powi(6))
}

/// Groove sizes of the norm: diameter of the centre line, width, depth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrooveSizes {
    pub diameter: f64,
    pub width: f64,
    pub depth: f64,
    /// Diameter of the wall the ring rests at, d_7 or d_8.
    pub wall: f64,
}

impl ORing {
    pub fn new() -> ORing {
        ORing {
            size: START_SIZE,
            pressure: Pressure::Inside,
            medium: Medium::Liquid,
            own_sizes: false,
            force: RingForce::Hardness,
            hardness: HARDNESS,
        }
    }

    pub fn ring(&self) -> Option<Size> {
        size(self.size)
    }

    pub fn cord(&self) -> Option<Cord> {
        cord(self.ring()?.d2)
    }

    /// The groove of DIN ISO 3601-2 for this ring, pressure and medium.
    pub fn groove(&self) -> Option<GrooveSizes> {
        let ring = self.ring()?;
        let cord = self.cord()?;
        let width = match self.medium {
            Medium::Liquid => cord.width_liquid,
            Medium::Gas => cord.width_gas,
        };
        let (wall, diameter) = match self.pressure {
            Pressure::Inside => (ring.d7, in_steps(ring.d7 - width)),
            Pressure::Outside => (ring.d8, in_steps(ring.d8 + width)),
        };
        Some(GrooveSizes {
            diameter,
            width,
            depth: cord.depth,
            wall,
        })
    }

    /// Young's modulus of the ring in N/mm^2.
    pub fn modulus(&self) -> f64 {
        modulus(self.hardness)
    }
}

impl Default for ORing {
    fn default() -> ORing {
        ORing::new()
    }
}
