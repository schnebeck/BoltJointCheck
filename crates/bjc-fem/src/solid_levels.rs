// BoltJointCheck - crates/bjc-fem/src/solid_levels.rs
// Node levels of a solid bolt along its axis.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers of `solid_shape` for the heights of the node levels: the split
//! of a range into layers, the graded levels next to the bearing planes
//! and the ends of the shank sections.

use bjc_core::fastener::Fastener;

/// Distances of the levels next to a bearing plane, over d: the layers at
/// the bearings grow from d/12 to d/4.
const GRADED: [f64; 2] = [1.0 / 12.0, 0.25];

/// Splits `[low, high]` into layers no higher than `step`; a range of no
/// height adds no level.
pub(crate) fn split(low: f64, high: f64, step: f64, levels: &mut Vec<f64>) {
    if high - low <= 1e-9 * step {
        return;
    }
    let count = ((high - low) / step).ceil().max(1.0) as usize;
    for index in 1..=count {
        levels.push(low + (high - low) * index as f64 / count as f64);
    }
}

/// Levels on both sides of the bearing plane at `plane`, at the heights
/// `GRADED` times d; each side keeps only those inside its room, given
/// below and above the plane.
pub(crate) fn graded(plane: f64, [below, above]: [f64; 2], d: f64) -> Vec<f64> {
    let mut keys = Vec::new();
    for offset in GRADED.map(|share| share * d) {
        if offset < below * (1.0 - 1e-9) {
            keys.push(plane - offset);
        }
        if offset < above * (1.0 - 1e-9) {
            keys.push(plane + offset);
        }
    }
    keys
}

/// The lower ends of the sections of the shank from the head downwards,
/// each with its radius: the listed sections, then the plain shank of the
/// radius `plain`. An end near a level in `keys` moves onto the nearest one
/// unless its section would vanish; any other end above `base` becomes a
/// level of its own.
pub(crate) fn section_ends(
    fastener: &Fastener,
    head: f64,
    plain: f64,
    d: f64,
    base: f64,
    keys: &mut Vec<f64>,
) -> Vec<(f64, f64)> {
    let mut ends = Vec::new();
    let mut depth = 0.0;
    for section in &fastener.shank_sections {
        depth += section.length;
        ends.push((head - depth, section.diameter / 2.0));
    }
    ends.push((head - fastener.shank_length.max(0.0), plain));
    let mut above = head;
    for end in ends.iter_mut() {
        let wanted = end.0;
        let apart = |key: &f64| (key - wanted).abs();
        let near = keys
            .iter()
            .copied()
            .filter(|key| apart(key) < 0.15 * d)
            .filter(|key| *key < above || wanted >= above)
            .min_by(|one, other| apart(one).total_cmp(&apart(other)));
        match near {
            Some(key) => end.0 = key,
            None if end.0 > base => keys.push(end.0),
            None => {}
        }
        above = end.0;
    }
    ends
}
