// BoltJointCheck - crates/bjc-app/src/ui/solid.rs
// Faces and edges of the solids that the 3D view is built from.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every solid stands upright: its axis is the bolt axis y. A patch is a flat
//! convex polygon or, without a fill, a closed line. Its normal points out of
//! the material, which tells the faces turned to the eye from the others.

use std::f64::consts::TAU;

/// Red, green, blue and opacity.
pub type Tint = [u8; 4];

pub struct Patch {
    pub points: Vec<[f64; 3]>,
    /// Unit normal that points out of the material.
    pub normal: [f64; 3],
    pub fill: Option<Tint>,
    pub outlined: bool,
}

/// Patches that are painted as one unit.
pub struct Solid {
    pub patches: Vec<Patch>,
    /// Point whose distance to the eye places the solid among the others.
    pub center: [f64; 3],
}

/// Upright circular or prismatic pillar about the axis through (x, z).
#[derive(Debug, Clone, Copy)]
pub struct Pillar {
    pub x: f64,
    pub z: f64,
    pub radius: f64,
    pub low: f64,
    pub high: f64,
    /// Number of flat sides; six gives a hexagon.
    pub sides: usize,
}

pub(super) const UPWARDS: [f64; 3] = [0.0, 1.0, 0.0];
pub(super) const DOWNWARDS: [f64; 3] = [0.0, -1.0, 0.0];
/// Pillars with at most this many sides show the edges between the sides.
const FACETED_SIDES: usize = 8;

impl Pillar {
    pub(super) fn corner(&self, index: usize, y: f64) -> [f64; 3] {
        let angle = TAU * index as f64 / self.sides as f64;
        [
            self.x + self.radius * angle.cos(),
            y,
            self.z + self.radius * angle.sin(),
        ]
    }

    pub(super) fn rim(&self, y: f64) -> Vec<[f64; 3]> {
        (0..self.sides).map(|index| self.corner(index, y)).collect()
    }

    /// Side faces. `outward` is 1 for the outside of a pillar and -1 for the
    /// wall of a bore, whose material lies away from the axis.
    pub(super) fn wall(
        &self,
        fill: Tint,
        outlined: bool,
        outward: f64,
    ) -> impl Iterator<Item = Patch> + '_ {
        (0..self.sides).map(move |index| {
            let middle = TAU * (index as f64 + 0.5) / self.sides as f64;
            Patch {
                points: vec![
                    self.corner(index, self.low),
                    self.corner(index + 1, self.low),
                    self.corner(index + 1, self.high),
                    self.corner(index, self.high),
                ],
                normal: [outward * middle.cos(), 0.0, outward * middle.sin()],
                fill: Some(fill),
                outlined,
            }
        })
    }

    pub(super) fn with_radius(self, radius: f64) -> Pillar {
        Pillar { radius, ..self }
    }

    /// Both ends with the normal that points away from the pillar.
    fn ends(&self) -> [(f64, [f64; 3]); 2] {
        [(self.low, DOWNWARDS), (self.high, UPWARDS)]
    }

    fn center(&self) -> [f64; 3] {
        [self.x, (self.low + self.high) / 2.0, self.z]
    }
}

/// Box between two opposite corners.
pub fn cuboid(min: [f64; 3], max: [f64; 3], fill: Tint) -> Solid {
    let ends = [min, max];
    let corner = |x: usize, y: usize, z: usize| [ends[x][0], ends[y][1], ends[z][2]];
    let faces = [
        (
            [1.0, 0.0, 0.0],
            [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]],
        ),
        (
            [-1.0, 0.0, 0.0],
            [[0, 0, 0], [0, 1, 0], [0, 1, 1], [0, 0, 1]],
        ),
        (UPWARDS, [[0, 1, 0], [1, 1, 0], [1, 1, 1], [0, 1, 1]]),
        (DOWNWARDS, [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]]),
        (
            [0.0, 0.0, 1.0],
            [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]],
        ),
        (
            [0.0, 0.0, -1.0],
            [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]],
        ),
    ];
    let patches = faces
        .into_iter()
        .map(|(normal, corners)| Patch {
            points: corners.iter().map(|c| corner(c[0], c[1], c[2])).collect(),
            normal,
            fill: Some(fill),
            outlined: true,
        })
        .collect();
    let center = [0, 1, 2].map(|axis| (min[axis] + max[axis]) / 2.0);
    Solid { patches, center }
}

/// Solid pillar with both end faces.
pub fn pillar(shape: Pillar, fill: Tint) -> Solid {
    let faceted = shape.sides <= FACETED_SIDES;
    let mut patches: Vec<Patch> = shape.wall(fill, faceted, 1.0).collect();
    for (y, normal) in shape.ends() {
        patches.push(Patch {
            points: shape.rim(y),
            normal,
            fill: Some(fill),
            outlined: true,
        });
    }
    Solid {
        patches,
        center: shape.center(),
    }
}

/// Hollow pillar: `shape` gives the outside, `bore` the radius of the hole.
pub fn tube(shape: Pillar, bore: f64, fill: Tint) -> Solid {
    let inner = shape.with_radius(bore);
    let walls = shape
        .wall(fill, false, 1.0)
        .chain(inner.wall(fill, false, -1.0));
    let mut patches: Vec<Patch> = walls.collect();
    for (y, normal) in shape.ends() {
        // The ring face is not convex; it is laid out as one strip per side.
        for index in 0..shape.sides {
            patches.push(Patch {
                points: vec![
                    shape.corner(index, y),
                    shape.corner(index + 1, y),
                    inner.corner(index + 1, y),
                    inner.corner(index, y),
                ],
                normal,
                fill: Some(fill),
                outlined: false,
            });
        }
        for rim in [shape.rim(y), inner.rim(y)] {
            patches.push(Patch {
                points: rim,
                normal,
                fill: None,
                outlined: true,
            });
        }
    }
    Solid {
        patches,
        center: shape.center(),
    }
}
