// MCalc - crates/mcalc-core/tests/norm_example_b4.rs
// Calculation example B4 of VDI 2230 Blatt 1:2015-11 as reference.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Example B4: connecting rod bearing cap with a necked-down bolt M8 of
//! class 12.9, eccentrically clamped (s_sym = 0.5 mm) and loaded
//! (a = 9.6 mm). The sample holds a plain shank bolt in its place, so the
//! clamped parts, the opening limit and the required clamp load follow the
//! example. The stresses of R9 are checked with the resiliences that the
//! example gives for its bolt.

use mcalc_core::calc::single::eccentric::stress_per_force;
use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::data::thread;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use std::f64::consts::PI;

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b4.mcalc");

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

fn cap() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

#[test]
fn b4_clamped_parts_match_r3() {
    let Verification {
        resilience,
        eccentric,
        ..
    } = verify(&cap()).unwrap();
    let eccentric = eccentric.unwrap();
    let layout = eccentric.layout;
    assert_within(layout.offset, 0.5, 1e-9);
    assert_within(layout.lever, 9.6, 1e-9);
    assert_within(layout.edge, 6.0, 1e-9);
    assert_within(layout.inertia, 3_600.0, 1e-9);
    assert_within(resilience.cone_tangent, 0.444, 2e-3);
    assert_within(resilience.limit_diameter, 32.3, 2e-3);
    assert_within(resilience.parts, 1.351e-6, 2e-2);
    assert_within(eccentric.body.inertia, 3_157.8, 2e-2);
    assert_within(eccentric.body.inertia_net, 2_837.8, 2e-2);
    assert_within(eccentric.parts_clamping, 1.368e-6, 2e-2);
    assert_within(eccentric.parts_loading, 1.685e-6, 2e-2);
    assert_within(resilience.introduction.unwrap(), 0.58, 2e-2);
    assert_within(eccentric.limit, 32.3, 2e-3);
}

#[test]
fn b4_required_clamp_load_matches_r2() {
    let preload = verify(&cap()).unwrap().preload;
    let demand = &preload.demands[0];
    assert_within(demand.clamp_friction, 16_267.0, 1e-3);
    assert_within(demand.clamp_opening, 13_465.0, 2e-2);
    assert_within(demand.clamp_required, 16_267.0, 1e-3);
}

/// Phi*_en and sigma_SAbo with delta_S = 8.62e-6 mm/N and l_ers = 65.98 mm
/// of the necked-down bolt.
#[test]
fn b4_alternating_stress_matches_r9_with_the_bolt_of_the_example() {
    let found = verify(&cap()).unwrap().eccentric.unwrap();
    let factor = 0.58 * found.parts_loading / (8.62e-6 + found.parts_clamping);
    assert_within(factor, 0.098, 2e-2);
    let thread = thread::lookup(8.0, 1.25).unwrap();
    let core_inertia = PI / 64.0 * thread.d3.powi(4);
    let bolt_bending = 65.98 / (210_000.0 * core_inertia);
    let ratio = found.body.resilience_net / bolt_bending;
    let distances = [found.layout.offset, found.layout.lever];
    let stress = stress_per_force(&thread, factor, distances, ratio);
    assert_within(stress * 5_000.0, 53.5, 2e-2);
}
