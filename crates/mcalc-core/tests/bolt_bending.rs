// MCalc - crates/mcalc-core/tests/bolt_bending.rs
// Bending resilience beta_S of the bolt from its pieces.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use mcalc_core::calc::single::verify;
use mcalc_core::data::thread::lookup;
use mcalc_core::project::Project;

const SAMPLE: &str = include_str!("../../../samples/bolt-pattern.mcalc");

#[test]
fn bending_resilience_sums_the_pieces_with_the_lengths_of_the_axial_one() {
    let joint = Project::from_text(SAMPLE).expect("sample").joint;
    let resilience = verify(&joint).expect("verification").resilience;
    let thread = lookup(12.0, 1.75).expect("thread");
    let nominal = PI * 12.0_f64.powi(4) / 64.0;
    let core = PI * thread.d3.powi(4) / 64.0;
    // Hexagon head 0.5 d, shank 20 mm, free thread 35 - 20 mm, engaged
    // core 0.5 d and nut 0.4 d, VDI 2230 Blatt 1, Eq. (33) and (34).
    let sum = (6.0 + 20.0 + 4.8) / nominal + (15.0 + 6.0) / core;
    let expected = sum / 205_000.0;
    let found = resilience.bolt_bending;
    assert!(
        (found - expected).abs() < 1e-9 * expected,
        "{found} {expected}"
    );
    let axial = resilience.pieces.resilience();
    assert!((axial - resilience.bolt).abs() < 1e-15, "{axial}");
}
