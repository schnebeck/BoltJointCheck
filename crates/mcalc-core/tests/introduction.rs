// MCalc - crates/mcalc-core/tests/introduction.rs
// Tests of the load introduction factor and the required clamp load.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::single::verify;
use mcalc_core::calc::CalcError;
use mcalc_core::introduction::{table_factor, Introduction, LoadCase};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;

fn assert_within(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn table_holds_the_printed_values() {
    assert_within(table_factor(LoadCase::Sv1, 0.0, 0.0), 0.70, 1e-12);
    assert_within(table_factor(LoadCase::Sv1, 0.3, 0.5), 0.04, 1e-12);
    assert_within(table_factor(LoadCase::Sv3, 0.1, 0.3), 0.20, 1e-12);
    assert_within(table_factor(LoadCase::Sv4, 0.2, 0.1), 0.19, 1e-12);
    assert_within(table_factor(LoadCase::Sv6, 0.0, 0.3), 0.14, 1e-12);
    assert_within(table_factor(LoadCase::Sv6, 0.3, 0.0), 0.10, 1e-12);
}

#[test]
fn table_is_interpolated_and_ends_with_its_last_step() {
    // Example B1 of the guideline: SV 4, a_k / h = 3.89 / 42, l_A = 0.
    assert_within(table_factor(LoadCase::Sv4, 0.0, 3.89 / 42.0), 0.346, 1e-3);
    assert_within(table_factor(LoadCase::Sv2, 0.05, 0.2), 0.3325, 1e-12);
    assert_within(table_factor(LoadCase::Sv1, 2.0, 3.0), 0.04, 1e-12);
    assert_within(table_factor(LoadCase::Sv5, 0.25, 0.4), 0.0775, 1e-12);
}

#[test]
fn factor_scales_the_additional_load_and_the_relief() {
    let rigid = verify(&Joint::example()).unwrap();
    assert_eq!(rigid.resilience.introduction, None);
    assert_within(
        rigid.resilience.factor_bolt,
        rigid.resilience.load_factor,
        1e-15,
    );
    assert_within(rigid.resilience.factor_clamp, 0.0, 1e-15);

    let mut joint = Joint::example();
    joint.assembly.introduction = Introduction::Given { factor: 0.4 };
    let given = verify(&joint).unwrap();
    let load_factor = given.resilience.load_factor;
    assert_eq!(given.resilience.introduction, Some(0.4));
    assert_within(given.resilience.factor_bolt, 0.4 * load_factor, 1e-15);
    assert_within(
        given.checks.additional_load,
        0.4 * rigid.checks.additional_load,
        1e-9,
    );
    for (with, without) in given.preload.demands.iter().zip(&rigid.preload.demands) {
        let relieved = (1.0 - 0.4 * load_factor) * with.axial;
        // Only a tensile load relieves the interface in (R5/1).
        let tension = with.axial.max(0.0);
        assert_within(
            with.preload_min - without.preload_min,
            (1.0 - 0.4 * load_factor) * tension - tension,
            1e-9,
        );
        assert_within(
            with.clamp_residual - without.clamp_residual,
            with.axial - relieved,
            1e-9,
        );
    }
}

#[test]
fn table_takes_the_clamp_length_as_height() {
    let mut joint = Joint::example();
    joint.assembly.introduction = Introduction::Table {
        case: LoadCase::Sv1,
        offset: 3.5,
        lever: 0.0,
    };
    let result = verify(&joint).unwrap();
    // l_K = 35 mm, a_k / h = 0.1.
    assert_within(result.resilience.introduction.unwrap(), 0.55, 1e-12);
}

#[test]
fn required_clamp_load_is_the_larger_demand() {
    let plain = verify(&Joint::example()).unwrap();
    let friction = plain.preload.demands[0].clamp_friction;
    assert!(friction > 0.0);
    let mut joint = Joint::example();
    joint.assembly.clamp_load = friction / 2.0;
    assert_eq!(verify(&joint).unwrap().preload, plain.preload);

    let raised = friction + 5000.0;
    joint.assembly.clamp_load = raised;
    let sealed = verify(&joint).unwrap();
    let demand = &sealed.preload.demands[0];
    assert_within(demand.clamp_required, raised, 1e-9);
    assert_within(demand.clamp_friction, friction, 1e-9);
    assert_within(
        demand.preload_min - plain.preload.demands[0].preload_min,
        5000.0,
        1e-9,
    );
    // Slipping is still measured against the clamp load for friction.
    assert_eq!(demand.slip_safety, plain.preload.demands[0].slip_safety);
}

#[test]
fn unusable_values_are_refused() {
    let mut joint = Joint::example();
    joint.assembly.introduction = Introduction::Given { factor: 1.2 };
    assert_eq!(verify(&joint).unwrap_err(), CalcError::AssemblyValue);
    joint.assembly.introduction = Introduction::RigidModel;
    joint.assembly.clamp_load = -1.0;
    assert_eq!(verify(&joint).unwrap_err(), CalcError::AssemblyValue);
}

#[test]
fn every_kind_of_introduction_survives_the_project_file() {
    let kinds = [
        Introduction::RigidModel,
        Introduction::Given { factor: 0.35 },
        Introduction::Table {
            case: LoadCase::Sv4,
            offset: 3.885,
            lever: 0.0,
        },
    ];
    for kind in kinds {
        let mut joint = Joint::example();
        joint.assembly.introduction = kind;
        joint.assembly.clamp_load = 1000.0;
        let project = Project::new(joint, Vec::new());
        let text = project.to_text().unwrap();
        assert_eq!(Project::from_text(&text).unwrap(), project, "{text}");
    }
}
