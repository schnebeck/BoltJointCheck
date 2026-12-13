// MCalc - crates/mcalc-core/tests/norm_example_b2.rs
// Calculation example B2 of VDI 2230 Blatt 1:2015-11 as reference.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::rigid::distribute;
use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::data::embedding::{guide, Loading, Roughness};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b2.mcalc");

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

/// Example B2: rigid coupling of EN-GJL-250, twelve hexagon head bolts
/// M16 x 80 - 10.9 with nuts on the pitch circle of 258 mm, torque of
/// 13 000 N m carried by friction.
fn coupling() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

#[test]
fn b2_torque_gives_the_transverse_load_per_bolt() {
    let (_, loads) = distribute(&coupling()).unwrap();
    assert_eq!(loads.len(), 12);
    for load in &loads {
        // F_Qmax = 2 M_T / (i D_t) = 8.4 kN.
        assert_within(load.shear_magnitude(), 8400.0, 1e-3);
        assert!(load.axial.abs() < 1e-6);
    }
}

#[test]
fn b2_resiliences_match_r3() {
    let resilience = verify(&coupling()).unwrap().resilience;
    assert_within(resilience.clamp_length, 60.0, 1e-12);
    assert_within(resilience.bolt, 2.249e-6, 2e-3);
    assert_within(resilience.cone_tangent, 0.598, 2e-3);
    assert_within(resilience.limit_diameter, 58.4, 2e-3);
    assert_within(resilience.parts, 0.781e-6, 2e-3);
}

#[test]
fn b2_embedding_follows_table_5() {
    // Shear load and Rz below 10 micrometres: 3 in the thread, 6 for head
    // and nut together, 2 in the interface.
    assert_within(
        guide_of(&coupling(), Roughness::Fine, Loading::Shear),
        0.011,
        1e-12,
    );
}

#[test]
fn b2_preload_and_checks_match_r4_to_r13() {
    let Verification {
        preload, checks, ..
    } = verify(&coupling()).unwrap();
    assert_within(preload.embedding_loss, 3630.0, 2e-3);
    assert_within(preload.demands[0].clamp_required, 56_000.0, 1e-3);
    assert_within(preload.required_min, 59_630.0, 1e-3);
    assert_within(preload.required_max, 95_408.0, 1e-3);
    // Table A1, M16 of class 10.9 with mu_G = mu_K = 0.12.
    assert_within(preload.permitted, 118_800.0, 5e-3);
    assert_within(preload.torque, 302_000.0, 1e-2);
    assert_within(preload.demands[0].clamp_residual, 70_620.0, 5e-3);
    let (_, slip_safety) = checks.slip.expect("transverse load");
    assert_within(slip_safety, 1.26, 5e-3);
    assert_eq!(checks.nut_carries, Some(true));
}

#[test]
fn b2_surface_pressure_matches_r10() {
    // The example bounds the bearing surface by the hole chamfer d_ha = 17.7 mm.
    let mut joint = coupling();
    joint.fasteners[0].hole_diameter = 17.7;
    let checks = verify(&joint).unwrap().checks;
    assert_within(checks.bearings[0].area, 151.5, 2e-3);
    assert_within(checks.pressure_assembly, 784.0, 5e-3);
    assert!(checks.pressure_safety > 1.0);
}

/// Guide value of the embedding at a bolting point of the first fastener type.
fn guide_of(joint: &Joint, roughness: Roughness, loading: Loading) -> f64 {
    guide(joint, &joint.fasteners[0], roughness, loading)
}
