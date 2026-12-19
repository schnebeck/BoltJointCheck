// BoltJointCheck - crates/bjc-fem/tests/common/drawn.rs
// Test helper: the accepted random joints of a seed in their order, some
// with an adjoining structure.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(dead_code)]

use bjc_core::adjoining::Adjoining;
use bjc_core::model::{Joint, ShapeKind};

use crate::valid::{accepted, draft, Dice};

/// Drafts the generator may spend on one accepted joint.
const TRIES: usize = 200;

/// A structure on the outer face of the first or the last body: solid or
/// hollow, a little smaller than the body, sometimes off its centre.
fn with_structure(joint: &Joint, dice: &mut Dice) -> Joint {
    let mut changed = joint.clone();
    let count = changed.bodies.len();
    let index = if dice.pick(2) == 0 { 0 } else { count - 1 };
    let body = &changed.bodies[index];
    let share = dice.between(0.5, 0.95);
    let outer = match body.shape {
        ShapeKind::Rectangle => [body.size_a * share, body.size_b * share],
        _ => [body.size_a * share, 0.0],
    };
    let shorter = match body.shape {
        ShapeKind::Rectangle => outer[0].min(outer[1]),
        _ => outer[0],
    };
    let hollow = body.shape == ShapeKind::Ring || dice.pick(2) == 0;
    let wall = hollow.then(|| shorter * dice.between(0.03, 0.3));
    let shift = body.size_a * dice.between(-0.05, 0.05);
    let structure = Adjoining {
        size_a: outer[0],
        size_b: outer[1],
        x: body.x + shift,
        z: body.z,
        height: body.thickness * dice.decades(0.5, 20.0),
        wall,
    };
    changed.bodies[index].adjoining = Some(structure);
    changed
}

/// The next accepted joint; one in three carries a structure where the
/// input checks accept it.
pub fn next(dice: &mut Dice) -> Option<Joint> {
    for _ in 0..TRIES {
        let joint = draft(dice);
        if !accepted(&joint) {
            continue;
        }
        if dice.pick(3) == 0 {
            let carried = with_structure(&joint, dice);
            if accepted(&carried) {
                return Some(carried);
            }
        }
        return Some(joint);
    }
    None
}

/// The accepted joint of the case of the seed, as the long run draws it.
pub fn case(seed: u64, case: usize) -> Joint {
    let mut dice = Dice(seed);
    for _ in 0..case {
        next(&mut dice).expect("an accepted joint");
    }
    next(&mut dice).expect("an accepted joint")
}
