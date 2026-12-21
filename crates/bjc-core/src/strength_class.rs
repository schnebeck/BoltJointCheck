// BoltJointCheck - crates/bjc-core/src/strength_class.rs
// Property classes and materials a bolt can be made of.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Steel bolts carry a property class of DIN EN ISO 898-1, stainless ones a
//! class of DIN EN ISO 3506-1:2020-08, Table 2: the grades A1, A2 and A3
//! have the values of A2, A5 those of A4. Bolts for low and high
//! temperatures are named by their material after DIN EN 10269:2014-02,
//! titanium bolts by the alloy of VDI 2230 Blatt 1:2015-11, Table A9. The
//! values stand in `data::strength`.

use serde::{Deserialize, Serialize};

/// Property class or material of the bolt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrengthClass {
    #[serde(rename = "4.6")]
    Class46,
    #[serde(rename = "5.6")]
    Class56,
    #[serde(rename = "8.8")]
    Class88,
    #[serde(rename = "10.9")]
    Class109,
    #[serde(rename = "12.9")]
    Class129,
    #[serde(rename = "A2-50")]
    A2Class50,
    #[serde(rename = "A2-70")]
    A2Class70,
    #[serde(rename = "A2-80")]
    A2Class80,
    #[serde(rename = "A4-50")]
    A4Class50,
    #[serde(rename = "A4-70")]
    A4Class70,
    #[serde(rename = "A4-80")]
    A4Class80,
    #[serde(rename = "25CrMo4")]
    CrMo25,
    #[serde(rename = "42CrMo4")]
    CrMo42,
    #[serde(rename = "21CrMoV5-7")]
    CrMoV21,
    #[serde(rename = "40CrMoV4-6")]
    CrMoV40,
    #[serde(rename = "X22CrMoV12-1")]
    X22CrMoV,
    #[serde(rename = "X5CrNi18-10")]
    X5CrNi,
    #[serde(rename = "X5CrNiMo17-12-2")]
    X5CrNiMo,
    #[serde(rename = "X6NiCrTiMoVB25-15-2")]
    X6NiCrTi,
    #[serde(rename = "NiCr20TiAl")]
    NiCr20TiAl,
    #[serde(rename = "TiAl6V4")]
    TiAl6V4,
}

impl StrengthClass {
    pub const ALL: [StrengthClass; 21] = [
        StrengthClass::Class46,
        StrengthClass::Class56,
        StrengthClass::Class88,
        StrengthClass::Class109,
        StrengthClass::Class129,
        StrengthClass::A2Class50,
        StrengthClass::A2Class70,
        StrengthClass::A2Class80,
        StrengthClass::A4Class50,
        StrengthClass::A4Class70,
        StrengthClass::A4Class80,
        StrengthClass::CrMo25,
        StrengthClass::CrMo42,
        StrengthClass::CrMoV21,
        StrengthClass::CrMoV40,
        StrengthClass::X22CrMoV,
        StrengthClass::X5CrNi,
        StrengthClass::X5CrNiMo,
        StrengthClass::X6NiCrTi,
        StrengthClass::NiCr20TiAl,
        StrengthClass::TiAl6V4,
    ];

    /// Designation of the class or the material as written in the standard.
    pub fn designation(self) -> &'static str {
        match self {
            StrengthClass::Class46 => "4.6",
            StrengthClass::Class56 => "5.6",
            StrengthClass::Class88 => "8.8",
            StrengthClass::Class109 => "10.9",
            StrengthClass::Class129 => "12.9",
            StrengthClass::A2Class50 => "A2-50",
            StrengthClass::A2Class70 => "A2-70",
            StrengthClass::A2Class80 => "A2-80",
            StrengthClass::A4Class50 => "A4-50",
            StrengthClass::A4Class70 => "A4-70",
            StrengthClass::A4Class80 => "A4-80",
            StrengthClass::CrMo25 => "25CrMo4",
            StrengthClass::CrMo42 => "42CrMo4",
            StrengthClass::CrMoV21 => "21CrMoV5-7",
            StrengthClass::CrMoV40 => "40CrMoV4-6",
            StrengthClass::X22CrMoV => "X22CrMoV12-1",
            StrengthClass::X5CrNi => "X5CrNi18-10",
            StrengthClass::X5CrNiMo => "X5CrNiMo17-12-2",
            StrengthClass::X6NiCrTi => "X6NiCrTiMoVB25-15-2",
            StrengthClass::NiCr20TiAl => "NiCr20TiAl",
            StrengthClass::TiAl6V4 => "TiAl6V4",
        }
    }

    /// Material number; none for a property class, which leaves the
    /// material open.
    pub fn number(self) -> Option<&'static str> {
        match self {
            StrengthClass::CrMo25 => Some("1.7218"),
            StrengthClass::CrMo42 => Some("1.7225"),
            StrengthClass::CrMoV21 => Some("1.7709"),
            StrengthClass::CrMoV40 => Some("1.7711"),
            StrengthClass::X22CrMoV => Some("1.4923"),
            StrengthClass::X5CrNi => Some("1.4301"),
            StrengthClass::X5CrNiMo => Some("1.4401"),
            StrengthClass::X6NiCrTi => Some("1.4980"),
            StrengthClass::NiCr20TiAl => Some("2.4952"),
            StrengthClass::TiAl6V4 => Some("3.7165"),
            _ => None,
        }
    }

    /// Property class number of a stainless steel bolt, 50, 70 or 80; none
    /// for every other bolt.
    pub fn stainless(self) -> Option<u8> {
        match self {
            StrengthClass::A2Class50 | StrengthClass::A4Class50 => Some(50),
            StrengthClass::A2Class70 | StrengthClass::A4Class70 => Some(70),
            StrengthClass::A2Class80 | StrengthClass::A4Class80 => Some(80),
            _ => None,
        }
    }

    /// High-strength steel bolts of DIN EN ISO 898-1; only for them VDI 2230
    /// Blatt 1, 5.5.3, gives guide values of the fatigue limit.
    pub fn high_strength(self) -> bool {
        matches!(
            self,
            StrengthClass::Class88 | StrengthClass::Class109 | StrengthClass::Class129
        )
    }
}
