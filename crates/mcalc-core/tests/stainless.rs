// MCalc - crates/mcalc-core/tests/stainless.rs
// Tests of bolts of austenitic stainless steel.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::assembly::StrengthClass;
use mcalc_core::calc::single::verify;
use mcalc_core::data::strength;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b2.mcalc");

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

/// Example B2 of VDI 2230 Blatt 1 with bolts M16 of the class `class`.
fn coupling(class: StrengthClass) -> Joint {
    let mut joint = Project::from_text(SAMPLE).expect("sample").joint;
    joint.fasteners[0].strength = class;
    joint
}

#[test]
fn table_values_of_the_classes() {
    // DIN EN ISO 3506-1, Table 2, and VDI 2230 Blatt 1, Table 7.
    let rows = [
        (StrengthClass::A2Class50, 500.0, 210.0, 0.80),
        (StrengthClass::A2Class70, 700.0, 450.0, 0.72),
        (StrengthClass::A4Class80, 800.0, 600.0, 0.68),
    ];
    for (class, tensile, proof, ratio) in rows {
        assert_eq!(strength::tensile_strength(class, 16.0), tensile);
        assert_eq!(strength::proof_stress(class, 16.0), proof);
        assert_eq!(strength::shear_ratio(class), ratio);
    }
    assert_eq!(strength::bolt_modulus(StrengthClass::A4Class70), 200_000.0);
    assert_eq!(strength::bolt_expansion(StrengthClass::A2Class70), 16.0);
}

#[test]
fn the_permitted_preload_follows_the_proof_stress() {
    let steel = verify(&coupling(StrengthClass::Class109)).unwrap();
    let stainless = verify(&coupling(StrengthClass::A4Class70)).unwrap();
    let ratio = stainless.preload.permitted / steel.preload.permitted;
    assert_within(ratio, 450.0 / 940.0, 1e-9);
}

#[test]
fn stainless_bolts_have_no_fatigue_limit() {
    let found = verify(&coupling(StrengthClass::A2Class70)).unwrap();
    assert_eq!(found.checks.fatigue_limit, None);
    assert_eq!(found.checks.fatigue_safety, None);
}

#[test]
fn stainless_bolts_shear_over_the_stress_area() {
    let found = verify(&coupling(StrengthClass::A2Class70)).unwrap();
    let shear = found.checks.shear.expect("transverse load");
    // The interface of B2 lies in the shank, A_S = 157 mm^2 counts anyway.
    assert_within(shear.area, 156.67, 1e-3);
    assert_within(shear.strength, 0.72 * 700.0, 1e-12);
}

#[test]
fn class_names_in_the_project_file() {
    let text = SAMPLE.replace("strength = \"10.9\"", "strength = \"A4-80\"");
    let joint = Project::from_text(&text).expect("loads").joint;
    assert_eq!(joint.fasteners[0].strength, StrengthClass::A4Class80);
}
