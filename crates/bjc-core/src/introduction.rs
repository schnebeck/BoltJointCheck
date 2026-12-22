// BoltJointCheck - crates/bjc-core/src/introduction.rs
// Load introduction factor n of a bolting point.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Source: VDI 2230 Blatt 1:2015-11, section 5.2.2.2 with Figure 22, Figure 23
//! and Table 2, and VDI 2230 Blatt 2:2014-12, note a) of Figure 2.

use serde::{Deserialize, Serialize};

use crate::assembly::JointKind;

/// Joint type by the places of the load introduction, Figure 22.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadCase {
    Sv1,
    Sv2,
    Sv3,
    Sv4,
    Sv5,
    Sv6,
}

impl LoadCase {
    pub const ALL: [LoadCase; 6] = [
        LoadCase::Sv1,
        LoadCase::Sv2,
        LoadCase::Sv3,
        LoadCase::Sv4,
        LoadCase::Sv5,
        LoadCase::Sv6,
    ];

    /// The joint types of a tapped thread joint, 5.2.2.2.
    pub const TAPPED: [LoadCase; 3] = [LoadCase::Sv1, LoadCase::Sv2, LoadCase::Sv4];

    /// The joint types that Table 2 offers for the kind of the joint.
    pub fn of(kind: JointKind) -> &'static [LoadCase] {
        match kind {
            JointKind::Through => &LoadCase::ALL,
            JointKind::Tapped => &LoadCase::TAPPED,
        }
    }

    pub fn fits(self, kind: JointKind) -> bool {
        LoadCase::of(kind).contains(&self)
    }

    /// Name of the joint type as written in the guideline.
    pub fn designation(self) -> &'static str {
        match self {
            LoadCase::Sv1 => "SV 1",
            LoadCase::Sv2 => "SV 2",
            LoadCase::Sv3 => "SV 3",
            LoadCase::Sv4 => "SV 4",
            LoadCase::Sv5 => "SV 5",
            LoadCase::Sv6 => "SV 6",
        }
    }
}

/// Steps of l_A / h and of a_k / h in Table 2. Beyond the last step the
/// values of the last step hold.
const LEVER_STEPS: [f64; 4] = [0.0, 0.1, 0.2, 0.3];
const OFFSET_STEPS: [f64; 4] = [0.0, 0.1, 0.3, 0.5];

/// Table 2: n by joint type, then by the step of l_A / h, then by the step
/// of a_k / h.
const FACTORS: [[[f64; 4]; 4]; 6] = [
    [
        [0.70, 0.55, 0.30, 0.13],
        [0.52, 0.41, 0.22, 0.10],
        [0.34, 0.28, 0.16, 0.07],
        [0.16, 0.14, 0.12, 0.04],
    ],
    [
        [0.57, 0.46, 0.30, 0.13],
        [0.44, 0.36, 0.21, 0.10],
        [0.30, 0.25, 0.16, 0.07],
        [0.16, 0.14, 0.12, 0.04],
    ],
    [
        [0.44, 0.37, 0.26, 0.12],
        [0.35, 0.30, 0.20, 0.09],
        [0.26, 0.23, 0.15, 0.07],
        [0.16, 0.14, 0.12, 0.04],
    ],
    [
        [0.42, 0.34, 0.25, 0.12],
        [0.33, 0.27, 0.16, 0.08],
        [0.23, 0.19, 0.12, 0.06],
        [0.14, 0.13, 0.10, 0.03],
    ],
    [
        [0.30, 0.25, 0.22, 0.10],
        [0.24, 0.21, 0.15, 0.07],
        [0.19, 0.17, 0.12, 0.06],
        [0.14, 0.13, 0.10, 0.03],
    ],
    [
        [0.15, 0.14, 0.14, 0.07],
        [0.13, 0.12, 0.10, 0.06],
        [0.11, 0.11, 0.09, 0.06],
        [0.10, 0.10, 0.08, 0.03],
    ],
];

/// Place of `value` among the steps: index of the step below it and the
/// share of the way to the next step.
fn place(steps: &[f64; 4], value: f64) -> (usize, f64) {
    let last = steps.len() - 1;
    if value <= steps[0] {
        return (0, 0.0);
    }
    if value >= steps[last] {
        return (last - 1, 1.0);
    }
    let below = steps.iter().rposition(|step| *step <= value).unwrap_or(0);
    let share = (value - steps[below]) / (steps[below + 1] - steps[below]);
    (below, share)
}

/// Load introduction factor n of Table 2 with linear interpolation.
/// `lever` is l_A / h and `offset` is a_k / h.
pub fn table_factor(case: LoadCase, lever: f64, offset: f64) -> f64 {
    let rows = &FACTORS[case as usize];
    let (row, row_share) = place(&LEVER_STEPS, lever);
    let (column, column_share) = place(&OFFSET_STEPS, offset);
    let along = |row: usize| {
        let values = &rows[row];
        values[column] + column_share * (values[column + 1] - values[column])
    };
    along(row) + row_share * (along(row + 1) - along(row))
}

/// How the working load enters the bolting point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum Introduction {
    /// Bolt loads of a rigid body model: the additional bolt load counts
    /// with n = 1 and the relief of the interface with n = 0.
    RigidModel,
    /// The factor n as it is given.
    Given { factor: f64 },
    /// The factor n of Table 2 for the distance a_k of the introduction
    /// point from the preloaded area and the length l_A of the connecting
    /// solid, both in mm.
    Table {
        case: LoadCase,
        offset: f64,
        lever: f64,
    },
}

impl Introduction {
    /// The factor n; none for the rigid body model. `height` is the height
    /// h of the basic solid.
    pub fn factor(&self, height: f64) -> Option<f64> {
        match *self {
            Introduction::RigidModel => None,
            Introduction::Given { factor } => Some(factor),
            Introduction::Table {
                case,
                offset,
                lever,
            } => Some(table_factor(case, lever / height, offset / height)),
        }
    }

    /// The factors n for the additional bolt load and for the relief of
    /// the interface.
    pub fn factors(&self, height: f64) -> [f64; 2] {
        self.factor(height).map_or([1.0, 0.0], |factor| [factor; 2])
    }

    pub fn usable(&self) -> bool {
        match *self {
            Introduction::RigidModel => true,
            Introduction::Given { factor } => (0.0..=1.0).contains(&factor),
            Introduction::Table { offset, lever, .. } => offset >= 0.0 && lever >= 0.0,
        }
    }
}
