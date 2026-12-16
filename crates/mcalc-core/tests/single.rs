// MCalc - crates/mcalc-core/tests/single.rs
// Tests of the single-bolt verification against table values and hand calculations.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use mcalc_core::assembly::{JointKind, StrengthClass};
use mcalc_core::calc::single::verify;
use mcalc_core::calc::{CalcError, CalcKind};
use mcalc_core::model::Joint;

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

/// VDI 2230 Blatt 1:2015-11, Table A1, M12 with mu_G = mu_K = 0.12:
/// F_MTab = 43.0, 63.2 and 74.0 kN for 8.8, 10.9 and 12.9; M_A = 84 N m for 8.8.
#[test]
fn permitted_preload_matches_table_a1() {
    let table = [
        (StrengthClass::Class88, 43_000.0),
        (StrengthClass::Class109, 63_200.0),
        (StrengthClass::Class129, 74_000.0),
    ];
    for (class, expected) in table {
        let mut joint = Joint::example();
        joint.fasteners[0].strength = class;
        let result = verify(&joint).unwrap();
        assert_within(result.preload.permitted, expected, 0.005);
    }
    let result = verify(&Joint::example()).unwrap();
    assert_within(result.preload.torque, 84_000.0, 0.01);
}

/// VDI 2230 Blatt 1:2015-11, Table A3, strength class 8.8 with mu_G = mu_K = 0.12:
/// M12x1.25 gives F_MTab = 48.0 kN and M_A = 90 N m, M12x1.5 gives 45.5 kN and 87 N m.
#[test]
fn permitted_preload_of_fine_threads_matches_table_a3() {
    let table = [(1.25, 48_000.0, 90_000.0), (1.5, 45_500.0, 87_000.0)];
    for (pitch, preload, torque) in table {
        let mut joint = Joint::example();
        joint.fasteners[0].pitch = pitch;
        let result = verify(&joint).unwrap();
        assert_within(result.preload.permitted, preload, 0.005);
        assert_within(result.preload.torque, torque, 0.01);
    }
}

#[test]
fn pitch_without_a_thread_is_named() {
    let mut joint = Joint::example();
    joint.fasteners[0].pitch = 1.0;
    assert_eq!(verify(&joint).unwrap_err(), CalcError::UnknownThread);
}

/// Example joint, calculated by hand with Eq. (19) to (31), (39), (40), (43) and (80).
#[test]
fn example_resilience_matches_the_hand_calculation() {
    let resilience = verify(&Joint::example()).unwrap().resilience;
    assert_within(resilience.clamp_length, 35.0, 1e-12);
    assert_within(resilience.bolt, 2.671_95e-6, 1e-5);
    assert_within(resilience.cone_tangent, 0.498_249, 1e-5);
    assert_within(resilience.limit_diameter, 34.038_7, 1e-5);
    assert_within(resilience.parts, 0.662_006e-6, 1e-5);
    assert_within(resilience.load_factor, 0.198_565, 1e-5);
}

/// Example joint, calculated by hand with (R2/1), (R4/1), (R5/1), (R6/1) and (R12/1).
#[test]
fn example_preload_is_governed_by_bolt_s2() {
    let joint = Joint::example();
    let preload = verify(&joint).unwrap().preload;
    assert_within(preload.embedding_loss, 3299.38, 1e-5);
    assert_eq!(joint.bolts()[preload.governing].name, "S2");
    // F_Kerf = 1756.4 / 0.15, F_A = 6325.
    assert_within(preload.required_min, 21_333.7, 1e-5);
    assert_within(preload.required_max, 1.6 * 21_333.7, 1e-5);
    let relieved = &preload.demands[3];
    assert_within(relieved.axial, -2325.0, 1e-9);
    assert_within(relieved.clamp_residual, 25_968.3, 1e-5);
}

/// A bolt under a compressive axial load asks for the clamp load and the
/// embedding loss only: (R5/1) with the unloaded state as the largest relief.
#[test]
fn compressive_load_does_not_lower_the_required_preload() {
    let joint = Joint::example();
    let preload = verify(&joint).unwrap().preload;
    let pressed = &preload.demands[3];
    assert!(pressed.axial < 0.0);
    let unloaded = pressed.clamp_required + preload.embedding_loss;
    assert_within(pressed.preload_min, unloaded, 1e-12);
    for demand in &preload.demands {
        assert!(demand.preload_min >= preload.embedding_loss);
    }
}

/// Example joint, calculated by hand with (R8/1) to (R8/5-2), (R9/1), (R9/5-1),
/// (R10/1), (R10/2) and (R12/4).
#[test]
fn example_checks_match_the_hand_calculation() {
    let joint = Joint::example();
    let found = verify(&joint).unwrap();
    let checks = found.checks;
    assert_within(checks.additional_load, 1255.92, 1e-5);
    assert_within(checks.working_stress, 555.273, 1e-5);
    assert_within(checks.yield_safety, 1.152_59, 1e-5);
    assert_within(checks.amplitude, 7.452_31, 1e-5);
    assert_within(checks.fatigue_limit.unwrap(), 48.875, 1e-12);
    assert_within(checks.fatigue_safety.unwrap(), 6.558_37, 1e-5);
    assert_within(checks.pressure_assembly, 588.224, 1e-5);
    // (R10/2) with F_Vmax = F_Mzul - F_Z: the pressure of F_Mzul + F_SAmax
    // less the share of the embedding loss.
    let area = found.preload.permitted / 588.224;
    let working = 605.361 - found.preload.embedding_loss / area;
    assert_within(checks.pressure_working, working, 1e-5);
    assert_within(checks.pressure_safety, 700.0 / working.max(588.224), 1e-5);
    let (index, safety) = checks.slip.unwrap();
    assert_eq!(joint.bolts()[index].name, "S2");
    assert_within(safety, 1.479_00, 1e-5);
}

/// A narrow joint has cones and a sleeve. Eq. (41) has to agree with the sum
/// of cone and sleeve from Eq. (46) to (50).
#[test]
fn cone_and_sleeve_agree_with_the_separate_formulas() {
    let mut joint = Joint::example();
    joint.fasteners[0].outer_diameter = 25.0;
    let resilience = verify(&joint).unwrap().resilience;
    assert!(joint.fasteners[0].outer_diameter < resilience.limit_diameter);

    let fastener = &joint.fasteners[0];
    let (head, hole, outer) = (fastener.head_diameter, fastener.hole_diameter, 25.0);
    let tangent = resilience.cone_tangent;
    let modulus = joint.bodies[0].material.modulus;
    let cone_height = (outer - head) / (2.0 * tangent);
    let spread = head + 2.0 * cone_height * tangent;
    let ratio = (head + hole) * (spread - hole) / ((head - hole) * (spread + hole));
    let cone = ratio.ln() / (modulus * hole * PI * tangent);
    let sleeve_height = resilience.clamp_length - 2.0 * cone_height;
    let sleeve = 4.0 * sleeve_height / (modulus * PI * (outer * outer - hole * hole));
    assert_within(resilience.parts, 2.0 * cone + sleeve, 1e-12);
}

/// In a tapped thread joint the first body carries the thread: l_K = 15 mm.
#[test]
fn tapped_joint_clamps_the_upper_bodies_only() {
    let mut joint = Joint::example();
    joint.assembly.joint_kind = JointKind::Tapped;
    assert_eq!(verify(&joint), Err(CalcError::ClampLength));

    joint.fasteners[0].shank_length = 5.0;
    let resilience = verify(&joint).unwrap().resilience;
    assert_within(resilience.clamp_length, 15.0, 1e-12);
    // Eq. (42): 0.348 + 0.013 ln(15 / 16.6) + 0.193 ln(40 / 16.6).
    assert_within(resilience.cone_tangent, 0.516_421, 1e-5);
}

#[test]
fn unusable_input_is_named() {
    let mut joint = Joint::example();
    joint.fasteners[0].diameter = 13.0;
    assert_eq!(verify(&joint), Err(CalcError::UnknownThread));

    let mut joint = Joint::example();
    joint.fasteners[0].head_diameter = 13.0;
    assert_eq!(verify(&joint), Err(CalcError::BearingArea));

    let mut joint = Joint::example();
    joint.fasteners[0].outer_diameter = 13.5;
    assert_eq!(verify(&joint), Err(CalcError::OuterDiameter));

    let mut joint = Joint::example();
    joint.fasteners[0].tightening_factor = 0.9;
    assert_eq!(verify(&joint), Err(CalcError::AssemblyValue));
}

#[test]
fn example_joint_yields_six_tables() {
    let tables = CalcKind::SingleBolt.run(&Joint::example()).unwrap();
    assert_eq!(tables.len(), 6);
    // Head and nut each bear on a clamped part.
    assert_eq!(tables[1].rows.len(), 2);
    // The transverse load brings the table of shearing and hole bearing.
    assert_eq!(tables[2].title, "table.shear");
    assert_eq!(tables[5].rows.len(), 4);
}
