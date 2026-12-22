// BoltJointCheck - crates/bjc-core/src/assembly.rs
// Bolt, tightening and material data shared by all bolts of the joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::introduction::Introduction;
pub use crate::strength_class::StrengthClass;

/// How the bolt is held in the joint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JointKind {
    /// Through-bolt joint with nut (DSV): all bodies are clamped.
    Through,
    /// Tapped thread joint (ESV): the first body carries the internal thread.
    Tapped,
}

impl JointKind {
    pub const ALL: [JointKind; 2] = [JointKind::Through, JointKind::Tapped];

    pub fn has_nut(self) -> bool {
        self == JointKind::Through
    }

    /// Joint coefficient w of VDI 2230 Blatt 1, Eq. (39).
    pub fn coefficient(self) -> f64 {
        match self {
            JointKind::Through => 1.0,
            JointKind::Tapped => 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeadKind {
    Hexagon,
    /// Cylinder head with internal drive.
    Socket,
    /// Countersunk head with internal drive in a conical countersink.
    Countersunk,
}

impl HeadKind {
    pub const ALL: [HeadKind; 3] = [HeadKind::Hexagon, HeadKind::Socket, HeadKind::Countersunk];
}

/// Cylindrical counterbore for the head. The head bears on its floor, so the
/// clamp length ends there.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counterbore {
    /// Depth t of the floor below the surface of the body.
    pub depth: f64,
    pub diameter: f64,
}

/// Usual safety against slipping under a static transverse load, VDI 2230
/// Blatt 1, R12; 1.8 is usual under an alternating one.
pub const SLIP_REQUIRED: f64 = 1.2;

/// Preset of the smallest friction in the interface: the lower end for
/// steel on steel, dry, VDI 2230 Blatt 1, Table A6.
pub const FRICTION_INTERFACE: f64 = 0.1;

pub fn slip_required_default() -> f64 {
    SLIP_REQUIRED
}

/// Data of the single-bolt verification that hold for the whole joint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assembly {
    pub joint_kind: JointKind,
    /// Smallest coefficient of friction in the interface, mu_Tmin.
    pub friction_interface: f64,
    /// Number q_F of interfaces that transmit the transverse force.
    pub interfaces: f64,
    /// Safety S_G,erf against slipping that the user requires; R12 holds
    /// above 1 (R12/4) and warns below this value.
    #[serde(default = "slip_required_default")]
    pub slip_required: f64,
    /// Lower working loads divided by the upper ones, from -1 to 1: 1 for
    /// loads at rest, 0 for loads that swell from zero, below 0 for loads
    /// that reverse their direction, see `calc::single::reversal`.
    pub load_ratio: f64,
    /// Height h_F of the parts that act as elastic bedding of a bolt row.
    pub bedding_height: f64,
    /// Clamp load F_KP that every bolting point has to keep, for sealing.
    pub clamp_load: f64,
    /// How the working load enters the bolting point.
    pub introduction: Introduction,
    /// Bending moments tilt the joint about the edge of the interface on
    /// the pressed side, a fixed axis of rotation (VDI 2230 Blatt 2,
    /// 6.3.1.4); otherwise about the centroid of the bolt array.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tilt_edge: bool,
    /// The bolts form a row in the direction of the transverse load, and
    /// the elastic plate shares the force along the row unevenly (VDI 2230
    /// Blatt 2, 6.6.3.2); otherwise every bolt carries an even share.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub row_shear: bool,
    /// A through-bolt joint whose two parts are point-symmetric to the
    /// middle of the interface: the lower part is loaded at the other end
    /// of the row (VDI 2230 Blatt 2, 6.4.5.2); otherwise mirror-symmetric.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub point_symmetric: bool,
}

impl Assembly {
    /// Through-bolt joint of steel with one interface.
    pub fn example() -> Assembly {
        Assembly {
            joint_kind: JointKind::Through,
            friction_interface: 0.15,
            interfaces: 1.0,
            slip_required: SLIP_REQUIRED,
            load_ratio: 0.0,
            bedding_height: 17.5,
            clamp_load: 0.0,
            introduction: Introduction::RigidModel,
            tilt_edge: false,
            row_shear: false,
            point_symmetric: false,
        }
    }

    pub fn has_nut(&self) -> bool {
        self.joint_kind.has_nut()
    }
}

impl Default for Assembly {
    /// The presets of a new joint.
    fn default() -> Assembly {
        Assembly {
            friction_interface: FRICTION_INTERFACE,
            ..Assembly::example()
        }
    }
}
