// BoltJointCheck - crates/bjc-fem/src/tet/unroll.rs
// Arc length along a wall and the way back into space.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A wall runs along a polygon, flat between its corners, or around a
//! circle as a cylinder. Its arc length s counts in the direction of the
//! upper chain from its first point. On a circle the points of each level
//! lie on the radius that keeps the area of the face, so the radius goes
//! linearly from the lower to the upper level.

use std::f64::consts::TAU;

use crate::outline::{distance, Point};

#[derive(Debug, Clone, PartialEq)]
pub enum Guide {
    /// Corners in the direction of the chain, the first at s = 0.
    Polygon(Vec<Point>),
    Circle {
        center: Point,
        radius: f64,
        /// Angle at s = 0 and sense of the chain, +1 counterclockwise.
        start: f64,
        turn: f64,
        /// Radius of the points at the lower and the upper level.
        reach: [f64; 2],
    },
}

pub struct Unrolled {
    pub guide: Guide,
    /// Arc length at every corner and at the end.
    pub lengths: Vec<f64>,
    pub heights: [f64; 2],
}

impl Unrolled {
    pub fn new(guide: Guide, heights: [f64; 2]) -> Unrolled {
        let lengths = match &guide {
            Guide::Polygon(corners) => {
                let mut lengths = vec![0.0];
                for at in 0..corners.len() {
                    let next = corners[(at + 1) % corners.len()];
                    lengths.push(lengths[at] + distance(corners[at], next));
                }
                lengths
            }
            Guide::Circle { radius, .. } => vec![0.0, TAU * radius],
        };
        Unrolled {
            guide,
            lengths,
            heights,
        }
    }

    pub fn length(&self) -> f64 {
        self.lengths[self.lengths.len() - 1]
    }

    /// Arc lengths of the corners strictly inside the wall.
    pub fn corners(&self) -> &[f64] {
        &self.lengths[1..self.lengths.len() - 1]
    }

    /// Point in space at arc length and height.
    pub fn at(&self, along: f64, height: f64) -> [f64; 3] {
        let plan = match &self.guide {
            Guide::Polygon(corners) => {
                let count = corners.len();
                let segment = self.lengths[1..count].partition_point(|length| *length <= along);
                let (from, to) = (corners[segment], corners[(segment + 1) % count]);
                let span = self.lengths[segment + 1] - self.lengths[segment];
                let share = ((along - self.lengths[segment]) / span).clamp(0.0, 1.0);
                [
                    from[0] + share * (to[0] - from[0]),
                    from[1] + share * (to[1] - from[1]),
                ]
            }
            Guide::Circle {
                center,
                radius,
                start,
                turn,
                reach,
            } => {
                let rise = (height - self.heights[0]) / (self.heights[1] - self.heights[0]);
                let reach = reach[0] + rise * (reach[1] - reach[0]);
                let angle = start + turn * along / radius;
                [
                    center[0] + reach * angle.cos(),
                    center[1] + reach * angle.sin(),
                ]
            }
        };
        [plan[0], height, plan[1]]
    }

    /// Arc length of a plan point on the wall, in [0, length).
    pub fn along(&self, point: Point) -> f64 {
        match &self.guide {
            Guide::Polygon(corners) => {
                let count = corners.len();
                let mut best = (f64::MAX, 0.0);
                for at in 0..count {
                    let (from, to) = (corners[at], corners[(at + 1) % count]);
                    let span = self.lengths[at + 1] - self.lengths[at];
                    let dot = (point[0] - from[0]) * (to[0] - from[0])
                        + (point[1] - from[1]) * (to[1] - from[1]);
                    let share = (dot / (span * span)).clamp(0.0, 1.0);
                    let foot = [
                        from[0] + share * (to[0] - from[0]),
                        from[1] + share * (to[1] - from[1]),
                    ];
                    let gap = distance(point, foot);
                    if gap < best.0 {
                        best = (gap, self.lengths[at] + distance(from, point).min(span));
                    }
                }
                best.1
            }
            Guide::Circle {
                center,
                radius,
                start,
                turn,
                ..
            } => {
                let angle = (point[1] - center[1]).atan2(point[0] - center[0]);
                let swept = (turn * (angle - start)).rem_euclid(TAU);
                if swept >= TAU {
                    0.0
                } else {
                    swept * radius
                }
            }
        }
    }
}
