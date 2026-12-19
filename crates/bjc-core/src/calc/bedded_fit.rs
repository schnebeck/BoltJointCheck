// BoltJointCheck - crates/bjc-core/src/calc/bedded_fit.rs
// Whether the bolts form a row that the elastically bedded beam can carry.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The beam model of VDI 2230 Blatt 2, 6.4.5, needs all bolts on one
//! straight line at equal pitch. The test places the bolts only; it does
//! not look at loads, bodies or fastener types, so it is cheap enough for
//! every frame of the input. When the bolts form no row, the result tells
//! the shape of the pattern as far as the layouts show it.

use super::bedded_row::line;
use crate::model::{Bolt, Joint, Layout};

/// Share of the span within which a bolt counts as lying on the line.
const LINE_TOLERANCE: f64 = 1e-6;

/// How the bolt pattern relates to a row of equal pitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowFit {
    /// All bolts lie on one straight line at equal pitch.
    Row,
    /// The joint has no bolts.
    NoBolts,
    /// The joint has a single bolt.
    OneBolt,
    /// A pattern places its bolts on a circle.
    Circle,
    /// A pattern places its bolts in a grid of several rows.
    Grid,
    /// The bolts lie on one straight line, but at unequal spacings.
    UnequalPitch,
    /// The bolts do not lie on one straight line.
    OffLine,
}

/// Whether every bolt lies on the line from the first bolt to the one
/// farthest from it.
fn on_one_line(bolts: &[Bolt]) -> bool {
    let first = &bolts[0];
    let offset = |bolt: &Bolt| [bolt.x - first.x, bolt.z - first.z];
    let length = |bolt: &Bolt| offset(bolt)[0].hypot(offset(bolt)[1]);
    let farthest = bolts
        .iter()
        .max_by(|a, b| length(a).total_cmp(&length(b)))
        .unwrap_or(first);
    let span = length(farthest);
    if span <= 0.0 {
        return false;
    }
    let direction = offset(farthest);
    bolts.iter().all(|bolt| {
        let [x, z] = offset(bolt);
        let beside = (x * direction[1] - z * direction[0]) / span;
        beside.abs() <= LINE_TOLERANCE * span
    })
}

/// The shape named by a pattern that cannot be a row.
fn pattern_shape(joint: &Joint) -> Option<RowFit> {
    joint
        .patterns
        .iter()
        .find_map(|pattern| match pattern.layout {
            Layout::Circle { count, .. } if count >= 3 => Some(RowFit::Circle),
            Layout::Grid {
                count_x, count_z, ..
            } if count_x >= 2 && count_z >= 2 => Some(RowFit::Grid),
            _ => None,
        })
}

/// How the bolts of the joint relate to a row of equal pitch.
pub fn row_fit(joint: &Joint) -> RowFit {
    let bolts = joint.bolts();
    match bolts.len() {
        0 => return RowFit::NoBolts,
        1 => return RowFit::OneBolt,
        _ => {}
    }
    if line(joint).is_ok() {
        return RowFit::Row;
    }
    if let Some(shape) = pattern_shape(joint) {
        return shape;
    }
    if on_one_line(&bolts) {
        RowFit::UnequalPitch
    } else {
        RowFit::OffLine
    }
}
