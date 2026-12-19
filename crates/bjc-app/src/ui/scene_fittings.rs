// BoltJointCheck - crates/bjc-app/src/ui/scene_fittings.rs
// Heads, nuts and washers of the bolts in the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fittings::Washer;
use bjc_core::model::Bolt;

use super::scene::{BOLT_TINT, ROUND_SIDES};
use super::solid::{pillar, tube, Pillar, Solid, Tint};

const HEXAGON_SIDES: usize = 6;
/// Head width in bolt diameters while no width is known.
const HEAD_FALLBACK: f64 = 1.5;
/// Ratio of the width across corners to the width across flats of a hexagon.
const ACROSS_CORNERS: f64 = 1.1547;
const WASHER_TINT: Tint = [214, 196, 150, 255];

/// Head or nut of the width `given`, across flats for a hexagon, between
/// two heights.
pub(super) fn fitting(bolt: &Bolt, given: f64, hexagon: bool, heights: [f64; 2]) -> Solid {
    let width = if given > bolt.diameter {
        given
    } else {
        HEAD_FALLBACK * bolt.diameter
    };
    let (sides, radius) = if hexagon {
        (HEXAGON_SIDES, width / 2.0 * ACROSS_CORNERS)
    } else {
        (ROUND_SIDES, width / 2.0)
    };
    let shape = Pillar {
        x: bolt.x,
        z: bolt.z,
        radius,
        low: heights[0],
        high: heights[1],
        sides,
    };
    pillar(shape, BOLT_TINT)
}

pub(super) fn washer(bolt: &Bolt, washer: &Washer, heights: [f64; 2]) -> Solid {
    let shape = Pillar {
        x: bolt.x,
        z: bolt.z,
        radius: washer.outer / 2.0,
        low: heights[0],
        high: heights[1],
        sides: ROUND_SIDES,
    };
    tube(shape, washer.inner / 2.0, WASHER_TINT)
}
