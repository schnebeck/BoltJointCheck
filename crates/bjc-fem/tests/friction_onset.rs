// BoltJointCheck - crates/bjc-fem/tests/friction_onset.rs
// A pair that closes away from its anchor enters without sticking stress.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! One pair of two nodes with the friction coefficient 0.1. While it is
//! open its upper node moves 4 um along x from the anchor; then it closes
//! under 200 N/mm2. A sticking spring there would carry 8000 N/mm2, far
//! beyond Coulomb's limit of 20 N/mm2. The pair enters its first closed
//! round free of shear, and the round after slides with the limit along
//! its distance from the anchor.

use bjc_fem::contact::{joint_pair, STIFFNESS};
use fem_contact::friction::Slide;
use fem_contact::Pair;

const FRICTION: f64 = 0.1;
const SHIFT: f64 = 0.004;
const PRESSURE: f64 = 200.0;

fn pair() -> Pair {
    joint_pair([0, 1], 1.0, 0, FRICTION, None)
}

#[test]
fn a_pair_closing_away_from_its_anchor_starts_free_of_shear_and_then_slides() {
    let pairs = [pair()];
    let mut slide = Slide::new(1, true);
    let open = [[0.0; 3], [SHIFT, 0.01, 0.0]];
    slide.renew(&pairs, &[false], &open);
    let shut = [[0.0; 3], [SHIFT, -PRESSURE / STIFFNESS, 0.0]];
    let first = slide.stress(0, &pairs[0], true, &shut);
    let limit = FRICTION * PRESSURE;
    assert!((first[0] - PRESSURE).abs() < 1e-9, "pressure {}", first[0]);
    assert!(
        first[1].hypot(first[2]) < 1e-3 * limit,
        "first closed round carries shear {first:?}"
    );
    slide.renew(&pairs, &[true], &shut);
    let next = slide.stress(0, &pairs[0], true, &shut);
    assert!(
        (next[1] - limit).abs() < 1e-3 * limit && next[2].abs() < 1e-9,
        "next round shear {next:?}, limit {limit}"
    );
}
