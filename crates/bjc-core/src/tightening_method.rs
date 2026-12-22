// BoltJointCheck - crates/bjc-core/src/tightening_method.rs
// Tightening methods with their guide values of the tightening factor.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, Table A8, and Table A5 for the
//! friction classes. The guide value of a method is a range; its upper end
//! holds without further knowledge of tool and joint, the lower one asks for
//! the conditions that the table lists.
//!
//! A bolt that is tightened under control of the yield point or of the
//! angle is designed for its smallest preload F_Mmin, and alpha_A = 1 stands
//! in the calculation (R5/2).

use serde::{Deserialize, Serialize};

use crate::fastener::Fastener;

/// Smallest coefficient of friction of the friction class B, Table A5; below
/// it lies class A.
const CLASS_B: f64 = 0.08;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TighteningMethod {
    /// Torque wrench, the torque from the estimated friction.
    TorqueEstimated,
    /// Torque wrench, the torque from tests on the original joint.
    TorqueTested,
    /// Hydraulic torque tool, set by its pressure.
    HydraulicTorque,
    AngleControlled,
    YieldControlled,
    /// Impulse driver with hydraulic pulse cell, controlled by torque or
    /// angle.
    ImpulseDriver,
    /// Hydraulic tensioning free of friction and torsion.
    HydraulicTension,
    /// Elongation measured mechanically.
    Elongation,
    /// Elongation measured by ultrasound.
    Ultrasound,
    /// Pressure screws in the nut or the head.
    PressureScrews,
    /// Nut of several parts with a threaded bushing.
    MultipartNut,
    /// Impact wrench, stalling driver or by hand.
    Impact,
}

impl TighteningMethod {
    pub const ALL: [TighteningMethod; 12] = [
        TighteningMethod::TorqueEstimated,
        TighteningMethod::TorqueTested,
        TighteningMethod::HydraulicTorque,
        TighteningMethod::AngleControlled,
        TighteningMethod::YieldControlled,
        TighteningMethod::ImpulseDriver,
        TighteningMethod::HydraulicTension,
        TighteningMethod::Elongation,
        TighteningMethod::Ultrasound,
        TighteningMethod::PressureScrews,
        TighteningMethod::MultipartNut,
        TighteningMethod::Impact,
    ];

    /// Guide values of alpha_A from the lowest to the largest. `friction` is
    /// the smallest coefficient of friction in the thread and under the
    /// head; the scatter of an estimated torque depends on its class.
    pub fn guide(self, friction: f64) -> [f64; 2] {
        match self {
            TighteningMethod::TorqueEstimated if friction < CLASS_B => [1.7, 2.5],
            TighteningMethod::TorqueEstimated => [1.6, 2.0],
            TighteningMethod::TorqueTested | TighteningMethod::HydraulicTorque => [1.4, 1.6],
            TighteningMethod::AngleControlled | TighteningMethod::YieldControlled => [1.2, 1.4],
            TighteningMethod::ImpulseDriver => [1.2, 2.0],
            TighteningMethod::HydraulicTension => [1.1, 1.4],
            TighteningMethod::Elongation => [1.1, 1.5],
            TighteningMethod::MultipartNut => [1.2, 1.5],
            TighteningMethod::Ultrasound => [1.1, 1.2],
            TighteningMethod::PressureScrews => [1.1, 1.3],
            TighteningMethod::Impact => [2.5, 4.0],
        }
    }

    /// Diameter in mm from which the table names the method; zero without
    /// one.
    pub fn least_diameter(self) -> f64 {
        match self {
            TighteningMethod::HydraulicTension => 20.0,
            TighteningMethod::PressureScrews => 24.0,
            TighteningMethod::MultipartNut | TighteningMethod::HydraulicTorque => 30.0,
            _ => 0.0,
        }
    }

    /// Whether the method takes the bolt to its yield point.
    pub fn beyond_yield(self) -> bool {
        matches!(
            self,
            TighteningMethod::AngleControlled | TighteningMethod::YieldControlled
        )
    }
}

impl Fastener {
    /// Guide values of alpha_A of the chosen method; none without a method
    /// and for a tightening beyond the yield point.
    pub fn tightening_guide(&self) -> Option<[f64; 2]> {
        let method = self.tightening_method?;
        let friction = self.friction_thread.min(self.friction_head);
        (!method.beyond_yield()).then(|| method.guide(friction))
    }
}
