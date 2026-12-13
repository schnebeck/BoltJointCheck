// MCalc - crates/mcalc-core/tests/norm_example_b1.rs
// Calculation example B1 of VDI 2230 Blatt 1:2015-11 as reference.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::assembly::StrengthClass;
use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::data::embedding::{guide, Loading, Roughness};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b1.mcalc");

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

/// Example B1: central bolt DIN EN ISO 4762 - M12 x 60 between the piston
/// (16MnCr5) and the piston rod (C45) of a hydraulic cylinder, axial load of
/// 24.9 kN. The example ends with strength class 10.9.
fn piston() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

/// The example treats the clamped piston like a through-bolt joint with the
/// mean bearing diameter d_Wm = (17.23 + 25) / 2 = 21.11 mm.
#[test]
fn b1_resiliences_and_load_factor_match_r3() {
    let resilience = verify(&piston()).unwrap().resilience;
    assert_within(resilience.clamp_length, 42.0, 1e-12);
    assert_within(resilience.bolt, 2.95e-6, 2e-3);
    assert_within(resilience.bearing, 21.11, 1e-3);
    assert_within(resilience.cone_tangent, 0.566, 2e-3);
    assert_within(resilience.limit_diameter, 44.9, 2e-3);
    assert_within(resilience.parts, 0.363e-6, 3e-3);
    assert_within(resilience.load_factor, 0.161, 5e-3);
    // SV 4 with a_k / h = 3.89 / 42 and l_A = 0: n = 0.35, Phi_n = 0.056.
    assert_within(resilience.introduction.unwrap(), 0.35, 2e-2);
    assert_within(resilience.factor_bolt, 0.056, 1e-2);
    assert_within(resilience.factor_clamp, 0.056, 1e-2);
}

#[test]
fn b1_embedding_follows_table_5() {
    // Axial load and Rz = 16 micrometres: thread 3, head 3, interface 2.
    assert_within(
        guide_of(&piston(), Roughness::Medium, Loading::Axial),
        0.008,
        1e-12,
    );
}

#[test]
fn b1_preloads_match_r4_to_r7() {
    let preload = verify(&piston()).unwrap().preload;
    assert_within(preload.embedding_loss, 2415.0, 3e-3);
    // Sealing asks for a residual clamp load of 1000 N.
    assert_within(preload.demands[0].clamp_required, 1000.0, 1e-12);
    assert_within(preload.required_min, 26_921.0, 2e-3);
    assert_within(preload.required_max, 48_458.0, 2e-3);
    // Table A1, M12 with mu_G = 0.1: 64.8 kN for 10.9 and 75.9 kN for 12.9.
    assert_within(preload.permitted, 64_800.0, 5e-3);
    let mut stronger = piston();
    stronger.fasteners[0].strength = StrengthClass::Class129;
    let preload = verify(&stronger).unwrap().preload;
    assert_within(preload.permitted, 75_900.0, 5e-3);
}

#[test]
fn b1_stresses_match_r8_and_r9() {
    let checks = verify(&piston()).unwrap().checks;
    assert_within(checks.additional_load, 1394.0, 1e-2);
    assert_within(checks.bolt_load, 66_194.0, 5e-3);
    assert_within(checks.working_stress, 819.0, 5e-3);
    assert_within(checks.yield_safety, 1.15, 5e-3);
    assert_within(checks.amplitude, 8.3, 2e-2);
    assert_within(checks.fatigue_limit.unwrap(), 48.9, 2e-3);
    assert!(checks.fatigue_safety.unwrap() > 5.0);
}

#[test]
fn b1_pressure_engagement_and_torque_match_r10_r11_and_r13() {
    let Verification {
        preload, checks, ..
    } = verify(&piston()).unwrap();
    assert_within(checks.bearings[0].area, 90.0, 2e-3);
    assert_within(checks.pressure_assembly, 720.0, 5e-3);
    assert!(checks.pressure_safety > 1.7);
    let engagement = checks.engagement.unwrap();
    assert_within(engagement.strength_ratio, 0.93, 5e-3);
    // The diagram gives m_eff / d = 0.8; the bolt offers 60 - 42 - 2 P.
    assert_within(engagement.required.unwrap(), 9.6, 2e-2);
    assert_within(engagement.available, 14.5, 1e-9);
    assert_within(preload.torque, 108_000.0, 1e-2);
}

/// Guide value of the embedding at a bolting point of the first fastener type.
fn guide_of(joint: &Joint, roughness: Roughness, loading: Loading) -> f64 {
    guide(joint, &joint.fasteners[0], roughness, loading)
}
