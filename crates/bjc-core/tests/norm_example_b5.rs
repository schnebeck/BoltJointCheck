// BoltJointCheck - crates/bjc-core/tests/norm_example_b5.rs
// Calculation example B5 of VDI 2230 Blatt 1:2015-11 as reference.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Example B5: cylinder cover with fifteen bolts DIN EN ISO 4762 M20 x 60
//! of class 10.9 under a pulsating internal pressure of 6 to 20 MPa,
//! eccentrically clamped (s_sym = -1.7 mm) and loaded (a = 24 mm). The
//! printed values are rounded; the tolerance is 2 %.

use bjc_core::calc::single::equations::comparative_stress;
use bjc_core::calc::single::{verify, Verification};
use bjc_core::model::Joint;
use bjc_core::project::Project;

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b5.bjc");

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

fn cover() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

#[test]
fn b5_resiliences_match_r3() {
    let Verification {
        resilience,
        eccentric,
        ..
    } = verify(&cover()).unwrap();
    let eccentric = eccentric.unwrap();
    assert_within(resilience.bolt, 1.157e-6, 2e-2);
    assert_within(resilience.bolt_bending, 5.93e-8, 2e-2);
    assert_within(resilience.cone_tangent, 0.564, 2e-2);
    assert_within(resilience.limit_diameter, 68.3, 2e-2);
    assert_within(resilience.parts, 0.2458e-6, 2e-2);
    assert_within(eccentric.body.inertia, 112_869.0, 2e-2);
    assert_within(eccentric.body.inertia_net, 101_370.0, 2e-2);
    assert_within(eccentric.parts_clamping, 0.250e-6, 2e-2);
    assert_within(eccentric.parts_loading, 0.184e-6, 2e-2);
    assert_within(resilience.introduction.unwrap(), 0.28, 2e-2);
    assert_within(resilience.factor_bolt, 0.057, 2e-2);
    assert_within(resilience.factor_clamp, 0.057, 2e-2);
}

#[test]
fn b5_clamp_load_and_preloads_match_r2_to_r6() {
    let Verification {
        preload, eccentric, ..
    } = verify(&cover()).unwrap();
    let layout = eccentric.unwrap().layout;
    assert_within(layout.edge, 13.8, 1e-9);
    assert_within(layout.lever, 24.0, 1e-9);
    assert_within(layout.area, 843.0, 2e-3);
    assert_within(layout.inertia, 109_875.0, 2e-3);
    let demand = &preload.demands[preload.governing];
    assert_within(demand.axial, 20_530.0, 2e-3);
    assert_within(demand.clamp_opening, 68_130.0, 2e-2);
    assert_within(demand.clamp_required, 68_130.0, 2e-2);
    assert_within(preload.embedding_loss, 5_703.0, 2e-2);
    assert_within(preload.required_min, 93_193.0, 2e-2);
    assert_within(preload.required_max, 158_428.0, 2e-2);
    assert_within(preload.permitted, 190_000.0, 2e-2);
    assert_within(preload.torque, 517_000.0, 2e-2);
}

#[test]
fn b5_working_and_alternating_stress_match_r8_and_r9() {
    let Verification {
        checks, eccentric, ..
    } = verify(&cover()).unwrap();
    let stress = eccentric.unwrap().stress(1.0);
    assert_within(stress, 1.734e-3, 2e-2);
    assert_within(checks.bolt_load, 191_170.0, 2e-2);
    // The print takes Eq. (150) without the bending stress M_Sb / W_b;
    // BoltJointCheck adds it, Eq. (149).
    let working = comparative_stress(780.3 + checks.bending, 257.3, 0.5);
    assert_within(checks.working_stress, working, 2e-2);
    assert_within(checks.yield_safety, 940.0 / working, 2e-2);
    assert_within(checks.amplitude, 12.5, 2e-2);
    assert_within(checks.fatigue_limit.unwrap(), 44.6, 2e-2);
    assert_within(checks.fatigue_safety.unwrap(), 3.56, 2e-2);
}

#[test]
fn b5_does_not_open_at_the_largest_load() {
    let found = verify(&cover()).unwrap().eccentric.unwrap();
    assert!(found.opening_limit.unwrap() > 20_530.0);
}
