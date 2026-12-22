// BoltJointCheck - crates/bjc-core/src/pattern.rs
// Bolt patterns: single bolts, rows, grids and bolt circles.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::fastener::Fastener;

/// Largest number of bolts along one direction of a pattern.
pub const COUNT_LIMIT: usize = 200;

/// Arrangement of the bolts of one pattern about its reference point.
/// Angles in degrees, counted from the x axis towards the z axis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum Layout {
    /// One bolt in the reference point.
    Single,
    /// `count` bolts in a line: the first one in the reference point, the
    /// others at `spacing` in the direction `angle`.
    Line {
        count: usize,
        spacing: f64,
        angle: f64,
    },
    /// `count_x` times `count_z` bolts: the first one in the reference
    /// point, the others at the spacings along x and z.
    Grid {
        count_x: usize,
        count_z: usize,
        spacing_x: f64,
        spacing_z: f64,
    },
    /// `count` bolts evenly on a circle of the diameter `diameter` about the
    /// reference point, the first one at `angle`.
    Circle {
        count: usize,
        diameter: f64,
        angle: f64,
    },
}

/// Kind of a layout without its values, for choices and texts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutKind {
    Single,
    Line,
    Grid,
    Circle,
}

impl LayoutKind {
    pub const ALL: [LayoutKind; 4] = [
        LayoutKind::Single,
        LayoutKind::Line,
        LayoutKind::Grid,
        LayoutKind::Circle,
    ];
}

impl Layout {
    pub fn kind(&self) -> LayoutKind {
        match self {
            Layout::Single => LayoutKind::Single,
            Layout::Line { .. } => LayoutKind::Line,
            Layout::Grid { .. } => LayoutKind::Grid,
            Layout::Circle { .. } => LayoutKind::Circle,
        }
    }

    /// Offsets of the bolts from the reference point as x and z.
    pub fn offsets(&self) -> Vec<[f64; 2]> {
        match *self {
            Layout::Single => vec![[0.0, 0.0]],
            Layout::Line {
                count,
                spacing,
                angle,
            } => {
                let (sine, cosine) = angle.to_radians().sin_cos();
                let step = |index: usize| index as f64 * spacing;
                (0..count.min(COUNT_LIMIT))
                    .map(|index| [step(index) * cosine, step(index) * sine])
                    .collect()
            }
            Layout::Grid {
                count_x,
                count_z,
                spacing_x,
                spacing_z,
            } => {
                let columns = count_z.min(COUNT_LIMIT);
                (0..count_x.min(COUNT_LIMIT))
                    .flat_map(|row| (0..columns).map(move |column| [row, column]))
                    .map(|[row, column]| [row as f64 * spacing_x, column as f64 * spacing_z])
                    .collect()
            }
            Layout::Circle {
                count,
                diameter,
                angle,
            } => {
                let radius = diameter / 2.0;
                let count = count.min(COUNT_LIMIT);
                let step = 360.0 / count.max(1) as f64;
                (0..count)
                    .map(|index| (angle + index as f64 * step).to_radians().sin_cos())
                    .map(|(sine, cosine)| [radius * cosine, radius * sine])
                    .collect()
            }
        }
    }
}

/// Bolts of one fastener type in one layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pattern {
    pub name: String,
    /// Reference point of the layout.
    pub x: f64,
    pub z: f64,
    /// Index of the fastener type in the list of the joint.
    pub fastener: usize,
    pub layout: Layout,
}

/// One bolt, placed by the position of its axis.
#[derive(Debug, Clone, PartialEq)]
pub struct Bolt {
    pub name: String,
    pub x: f64,
    pub z: f64,
    /// Index of the fastener type in the list of the joint.
    pub fastener: usize,
    /// Nominal thread diameter d of the type.
    pub diameter: f64,
    /// Thread pitch P of the type.
    pub pitch: f64,
}

impl Pattern {
    /// A single bolt of the first fastener type.
    pub fn single(name: &str, x: f64, z: f64) -> Pattern {
        Pattern {
            name: name.to_string(),
            x,
            z,
            fastener: 0,
            layout: Layout::Single,
        }
    }

    /// The pattern as single bolts: one pattern for every bolt, with the
    /// name and the place that `bolts` gives it.
    pub fn singles(&self) -> Vec<Pattern> {
        let single = |bolt: Bolt| Pattern {
            fastener: self.fastener,
            ..Pattern::single(&bolt.name, bolt.x, bolt.z)
        };
        self.bolts(&[]).into_iter().map(single).collect()
    }

    /// The bolts of the pattern with the thread of their type in
    /// `fasteners`; a type that the list does not hold leaves the thread
    /// at zero. A single bolt has the name of the pattern, the bolts of the
    /// other layouts are numbered behind it.
    pub fn bolts(&self, fasteners: &[Fastener]) -> Vec<Bolt> {
        let single = self.layout == Layout::Single;
        let name = |index: usize| match single {
            true => self.name.clone(),
            false => format!("{}-{}", self.name, index + 1),
        };
        let kind = fasteners.get(self.fastener);
        let thread = kind.map_or([0.0, 0.0], |kind| [kind.diameter, kind.pitch]);
        self.layout
            .offsets()
            .iter()
            .enumerate()
            .map(|(index, offset)| Bolt {
                name: name(index),
                x: self.x + offset[0],
                z: self.z + offset[1],
                fastener: self.fastener,
                diameter: thread[0],
                pitch: thread[1],
            })
            .collect()
    }
}
