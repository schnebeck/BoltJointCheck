// BoltJointCheck - crates/bjc-fem/src/surface_rods.rs
// Bolts held as beams, as rods beside the mesh surface, for display.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A bolt without a solid has no elements: the calculation joins its two
//! reference points, foot and head, by a beam. The rod keeps these points
//! with their displacements in both steps.

use crate::fem_bolts::FemBolt;
use crate::outcome::ends;
use crate::steps::Steps;
use crate::surface::Rod;

/// The bolts without a solid as rods between their two reference points.
pub(crate) fn rods(bolts: &[FemBolt], steps: &Steps) -> Vec<Rod> {
    let single = |value: [f64; 3]| value.map(|part| part as f32);
    let beams = bolts
        .iter()
        .enumerate()
        .filter(|(_, bolt)| bolt.solid.is_none());
    let rod = |(index, bolt): (usize, &FemBolt)| {
        let moves = steps.settled.each_ref().map(|step| {
            let both = ends(&step.run, index);
            [[both[0], both[1], both[2]], [both[6], both[7], both[8]]].map(single)
        });
        Rod {
            bolt: index,
            ends: [single(bolt.foot), single(bolt.head)],
            moves,
        }
    };
    beams.map(rod).collect()
}
