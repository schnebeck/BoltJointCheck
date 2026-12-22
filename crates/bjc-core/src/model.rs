// BoltJointCheck - crates/bjc-core/src/model.rs
// Data model of a multi-bolt joint: clamped bodies, bolts and external loads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::adjoining::Adjoining;
use crate::assembly::Assembly;
use crate::data::hot_moduli;
use crate::fastener::Fastener;
use crate::fem::FemSetup;
use crate::groove::Groove;
use crate::hot_body::HotStrength;
use crate::material::Material;
pub use crate::pattern::{Bolt, Layout, LayoutKind, Pattern};

/// Outline of a clamped body in the interface plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShapeKind {
    /// `size_a` is the extent in x, `size_b` the extent in z.
    Rectangle,
    /// `size_a` is the diameter, `size_b` is unused.
    Disc,
    /// `size_a` is the outer diameter, `size_b` the bore diameter.
    Ring,
}

impl ShapeKind {
    pub const ALL: [ShapeKind; 3] = [ShapeKind::Rectangle, ShapeKind::Disc, ShapeKind::Ring];
}

/// One clamped body. Bodies are stacked along y in the order of the list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    pub name: String,
    pub shape: ShapeKind,
    pub size_a: f64,
    pub size_b: f64,
    /// Centre of the outline.
    pub x: f64,
    pub z: f64,
    pub thickness: f64,
    pub material: Material,
    /// Structure on the outer face of the first or the last body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adjoining: Option<Adjoining>,
    /// Ring groove in the upper face, at the interface with the next body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groove: Option<Groove>,
    /// Operating temperature in degC; the joint is assembled at
    /// `ROOM_TEMPERATURE`.
    #[serde(default = "room_temperature")]
    pub temperature: f64,
    /// Young's modulus E_PT at the operating temperature; none takes the
    /// derived value of `Body::hot_modulus`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modulus_hot: Option<f64>,
    /// Strengths at the operating temperature that the user states.
    #[serde(default, skip_serializing_if = "HotStrength::is_empty")]
    pub hot: HotStrength,
}

impl Body {
    /// E_PT: the own value, or E with the decrease of Table A10 for a
    /// material that the table lists, E itself for any other.
    pub fn hot_modulus(&self) -> f64 {
        self.modulus_hot
            .unwrap_or_else(|| self.derived_hot_modulus())
    }

    pub fn derived_hot_modulus(&self) -> f64 {
        let ratio =
            hot_moduli::row_of(&self.material.name).map_or(1.0, |row| row.ratio(self.temperature));
        self.material.modulus * ratio
    }
}

/// Temperature at assembly in degC.
pub const ROOM_TEMPERATURE: f64 = 20.0;

pub fn room_temperature() -> f64 {
    ROOM_TEMPERATURE
}

/// External load: a force and a moment acting at one point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Load {
    pub name: String,
    /// Point of application as x, y, z; y is the height above the interface plane.
    pub point: [f64; 3],
    /// Components along x, y and z.
    pub force: [f64; 3],
    /// Moments about x, y and z.
    pub moment: [f64; 3],
    /// F_y is the internal pressure p A_I on a circular plate clamped all
    /// round on the bolt circle (VDI 2230 Blatt 2, 6.3.2.4, Figure 20).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plate_pressure: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Joint {
    pub bodies: Vec<Body>,
    /// The fastener types; a pattern names its type by the index here.
    pub fasteners: Vec<Fastener>,
    pub patterns: Vec<Pattern>,
    pub loads: Vec<Load>,
    pub assembly: Assembly,
    /// Settings of the finite element calculation.
    #[serde(default, skip_serializing_if = "FemSetup::is_default")]
    pub fem: FemSetup,
}

impl Default for Joint {
    /// A joint without bodies, bolts and loads; it holds one fastener type,
    /// as every joint does.
    fn default() -> Joint {
        Joint {
            bodies: Vec::new(),
            fasteners: vec![Fastener::example()],
            patterns: Vec::new(),
            loads: Vec::new(),
            assembly: Assembly::default(),
            fem: FemSetup::default(),
        }
    }
}

impl Joint {
    /// All bolts of all patterns, in the order of the patterns.
    pub fn bolts(&self) -> Vec<Bolt> {
        let bolts = |pattern: &Pattern| pattern.bolts(&self.fasteners);
        self.patterns.iter().flat_map(bolts).collect()
    }

    /// Indices of the fastener types that at least one bolt uses, ascending.
    pub fn used_fasteners(&self) -> Vec<usize> {
        let used = |index: &usize| self.patterns.iter().any(|row| row.fastener == *index);
        (0..self.fasteners.len()).filter(used).collect()
    }

    /// Name of the fastener type `index` that no other type has: a name given
    /// twice, or none, gets the place of the type in the list behind it.
    pub fn fastener_label(&self, index: usize) -> String {
        let name = |index: usize| self.fasteners.get(index).map_or("", |kind| &kind.name);
        let own = name(index);
        let twice = (0..self.fasteners.len()).any(|other| other != index && name(other) == own);
        if twice || own.trim().is_empty() {
            format!("{own} #{}", index + 1).trim().to_string()
        } else {
            own.to_string()
        }
    }

    /// Adds a copy of the fastener type `index` behind the last type. The
    /// copy gets the first free name of the form "name (2)"; the result is
    /// its index.
    pub fn copy_fastener(&mut self, index: usize) -> Option<usize> {
        let mut copy = self.fasteners.get(index)?.clone();
        let taken = |name: &str| self.fasteners.iter().any(|kind| kind.name == name);
        let numbered = |number: usize| format!("{} ({number})", copy.name);
        let free = (2..self.fasteners.len() + 3).find(|number| !taken(&numbered(*number)));
        copy.name = numbered(free?);
        self.fasteners.push(copy);
        Some(self.fasteners.len() - 1)
    }

    /// Removes the fastener type `index`. Its patterns go to the first type,
    /// the patterns of the types behind it follow their type. The last type
    /// stays; the result tells whether a type was removed.
    pub fn remove_fastener(&mut self, index: usize) -> bool {
        if self.fasteners.len() < 2 || index >= self.fasteners.len() {
            return false;
        }
        self.fasteners.remove(index);
        for pattern in &mut self.patterns {
            pattern.fastener = match pattern.fastener {
                used if used == index => 0,
                behind if behind > index => behind - 1,
                before => before,
            };
        }
        true
    }
}
