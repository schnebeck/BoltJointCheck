// BoltJointCheck - crates/bjc-core/tests/bolt_materials.rs
// Bolts of a named material and of the classes 4.6 and 5.6.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::StrengthClass;
use bjc_core::calc::single::verify;
use bjc_core::data::{materials, strength};
use bjc_core::fastener::Fastener;
use bjc_core::fittings::NutClass;
use bjc_core::model::Joint;
use bjc_core::project::Project;

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b2.bjc");

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

fn coupling(class: StrengthClass) -> Joint {
    let mut joint = Project::from_text(SAMPLE).expect("sample").joint;
    joint.fasteners[0].strength = class;
    joint
}

#[test]
fn table_values_of_the_materials() {
    // DIN EN ISO 898-1, Table 3; DIN EN 10269, Tables 4, 5, A.1 and A.2;
    // VDI 2230 Blatt 1, Table A9: R_m, R_p0,2, E and alpha_T.
    let rows = [
        (StrengthClass::Class46, [400.0, 240.0, 205_000.0, 11.5]),
        (StrengthClass::Class56, [500.0, 300.0, 205_000.0, 11.5]),
        (StrengthClass::CrMo25, [600.0, 440.0, 211_000.0, 11.1]),
        (StrengthClass::CrMo42, [860.0, 730.0, 205_000.0, 11.5]),
        (StrengthClass::CrMoV21, [700.0, 550.0, 211_000.0, 11.1]),
        (StrengthClass::CrMoV40, [850.0, 700.0, 211_000.0, 11.1]),
        (StrengthClass::X22CrMoV, [800.0, 600.0, 216_000.0, 11.0]),
        (StrengthClass::X5CrNi, [500.0, 190.0, 200_000.0, 16.0]),
        (StrengthClass::X5CrNiMo, [500.0, 200.0, 200_000.0, 16.0]),
        (StrengthClass::X6NiCrTi, [900.0, 600.0, 211_000.0, 17.0]),
        (StrengthClass::NiCr20TiAl, [1000.0, 600.0, 216_000.0, 12.9]),
        (StrengthClass::TiAl6V4, [890.0, 820.0, 110_000.0, 8.6]),
    ];
    for (class, [tensile, proof, modulus, expansion]) in rows {
        for d in [12.0, 24.0] {
            assert_eq!(strength::tensile_strength(class, d), tensile, "{class:?}");
            assert_eq!(strength::proof_stress(class, d), proof, "{class:?}");
        }
        assert_eq!(strength::bolt_modulus(class), modulus, "{class:?}");
        assert_eq!(strength::bolt_expansion(class), expansion, "{class:?}");
    }
}

/// The shear strength of a bolt material does not exceed the guide value of
/// Table A9 for the same material in the body.
#[test]
fn shear_strengths_stay_below_the_table_of_the_bodies() {
    let mut compared = 0;
    for class in StrengthClass::ALL {
        let Some(listed) = class.number().and_then(materials::by_name) else {
            continue;
        };
        let bolt = strength::shear_ratio(class) * strength::tensile_strength(class, 12.0);
        assert!(bolt <= listed.shear_strength, "{class:?}: {bolt}");
        compared += 1;
    }
    assert_eq!(compared, 5);
}

#[test]
fn every_choice_verifies_and_keeps_its_name_in_the_file() {
    for class in StrengthClass::ALL {
        let name = class.designation();
        let text = SAMPLE.replace("strength = \"10.9\"", &format!("strength = \"{name}\""));
        let joint = Project::from_text(&text).expect("loads").joint;
        assert_eq!(joint.fasteners[0].strength, class);
        let found = verify(&joint).expect("result");
        let rated = found.checks.fatigue_limit.is_some();
        assert_eq!(rated, ["8.8", "10.9", "12.9"].contains(&name), "{name}");
    }
}

#[test]
fn the_permitted_preload_follows_the_proof_stress() {
    let class = verify(&coupling(StrengthClass::Class109)).unwrap();
    let material = verify(&coupling(StrengthClass::CrMoV21)).unwrap();
    let ratio = material.preload.permitted / class.preload.permitted;
    assert_within(ratio, 550.0 / 940.0, 1e-9);
}

#[test]
fn a_nut_is_at_least_as_strong_as_its_bolt() {
    let rows = [
        (StrengthClass::Class46, NutClass::Class8),
        (StrengthClass::Class88, NutClass::Class8),
        (StrengthClass::A4Class80, NutClass::Class8),
        (StrengthClass::CrMo25, NutClass::Class8),
        (StrengthClass::CrMo42, NutClass::Class10),
        (StrengthClass::NiCr20TiAl, NutClass::Class10),
        (StrengthClass::Class109, NutClass::Class10),
        (StrengthClass::Class129, NutClass::Class12),
    ];
    for (bolt, nut) in rows {
        assert_eq!(NutClass::matching(bolt), nut, "{bolt:?}");
    }
}

/// E_T / E at 300 degC after VDI 2230 Blatt 1, Table A10.
#[test]
fn the_modulus_in_service_follows_the_own_row() {
    let rows = [
        (StrengthClass::CrMo25, 186.0 / 211.0),
        (StrengthClass::CrMo42, 186.0 / 211.0),
        (StrengthClass::X22CrMoV, 190.0 / 216.0),
        (StrengthClass::X5CrNiMo, 179.0 / 200.0),
        (StrengthClass::X6NiCrTi, 192.0 / 211.0),
        (StrengthClass::NiCr20TiAl, 202.0 / 216.0),
        (StrengthClass::TiAl6V4, 1.0),
    ];
    for (class, ratio) in rows {
        let bolt = Fastener {
            strength: class,
            modulus_bolt: strength::bolt_modulus(class),
            temperature: 300.0,
            ..Fastener::example()
        };
        assert_within(bolt.hot_modulus() / bolt.modulus_bolt, ratio, 1e-12);
    }
}
