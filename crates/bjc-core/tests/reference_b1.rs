// l10n: de
// BoltJointCheck - crates/bjc-core/tests/reference_b1.rs
// Every printed value of example B1 of VDI 2230 Blatt 1:2015-11 against the calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Example B1: central bolt DIN EN ISO 4762 M12 x 60 - 10.9 of a hydraulic
//! piston, axial load 24.9 kN, residual clamp load 1000 N. The chain is the
//! sample project; the step feeds the values the guideline prints into the
//! equation of BoltJointCheck. docs/validation/b1.md discusses every deviation.

mod reference;

use bjc_core::assembly::StrengthClass;
use bjc_core::calc::single::equations as eq;
use bjc_core::calc::single::{verify, Verification};
use bjc_core::data::thread::{circle_area, coarse};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use reference::{agree, check, row, Row};

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b1.bjc");

/// Printed values the steps start from.
const MODULUS: f64 = 2.05e5;
const AXIAL: f64 = 24_900.0;
const NOMINAL_AREA: f64 = 113.1;
const CORE_AREA: f64 = 76.25;
const STRESS_AREA: f64 = 84.3;
const STRESS_DIAMETER: f64 = 10.356;
const PITCH: f64 = 1.75;
const PITCH_DIAMETER: f64 = 10.863;
const HOLE: f64 = 13.5;
const HEAD_BEARING: f64 = 17.23;
const CLAMP_LENGTH: f64 = 42.0;
const FRICTION: f64 = 0.1;
/// Resiliences are shown in 10^-6 mm/N, forces of R7 in kN, the torque in N m.
const MICRO: f64 = 1e6;
const KILO: f64 = 1e-3;

fn piston() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn resilience_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let pieces = &r.pieces;
    let bar = |length: f64, area: f64| eq::bar_resilience(length, MODULUS, area) * MICRO;
    let bearing = (HEAD_BEARING + 25.0) / 2.0;
    let base = piston().fasteners[0].base_diameter;
    let cone = eq::cone_resilience(21.11, CLAMP_LENGTH / 2.0, HOLE, 0.566, MODULUS);
    let unit = "10⁻⁶ mm/N";
    vec![
        row("R3", "δ_SK", unit)
            .printed(0.207, 3)
            .chain(pieces.head.resilience() * MICRO, 2e-3)
            .step(bar(0.4 * 12.0, NOMINAL_AREA)),
        row("R3", "δ_1", unit)
            .printed(1.035, 3)
            .chain(pieces.shank.resilience() * MICRO, 2e-3)
            .step(bar(24.0, NOMINAL_AREA)),
        row("R3", "δ_Gew", unit)
            .printed(1.152, 3)
            .chain(pieces.thread.resilience() * MICRO, 5e-3)
            .step(bar(18.0, CORE_AREA)),
        row("R3", "δ_G", unit)
            .printed(0.384, 3)
            .chain(pieces.engaged.resilience() * MICRO, 5e-3)
            .step(bar(0.5 * 12.0, CORE_AREA)),
        row("R3", "δ_M", unit)
            .printed(0.171, 3)
            .chain(pieces.nut.resilience() * MICRO, 5e-3)
            .step(bar(0.33 * 12.0, NOMINAL_AREA)),
        row("R3", "δ_S", unit)
            .printed(2.95, 2)
            .chain(r.bolt * MICRO, 2e-3)
            .step(0.207 + 1.035 + 1.152 + 0.384 + 0.171),
        row("R3", "d_Wm", "mm")
            .printed(21.11, 2)
            .chain(r.bearing, 1e-3)
            .step(bearing),
        row("R3", "β_L", "–")
            .printed(1.99, 2)
            .chain(r.clamp_length / r.bearing, 1e-3)
            .step(CLAMP_LENGTH / 21.11),
        row("R3", "y", "–")
            .printed(3.79, 2)
            .chain(base / r.bearing, 1e-3)
            .step(80.0 / 21.11),
        row("R3", "tan φ_D", "–")
            .printed(0.566, 3)
            .chain(r.cone_tangent, 2e-3)
            .step(eq::cone_tangent_through(1.99, 3.79)),
        row("R3", "D_A,Gr", "mm")
            .printed(44.9, 1)
            .chain(r.limit_diameter, 2e-3)
            .step(eq::limit_diameter(21.11, 1.0, CLAMP_LENGTH, 0.566)),
        row("R3", "δ_P", unit)
            .printed(0.363, 3)
            .chain(r.parts * MICRO, 3e-3)
            .step(2.0 * cone * MICRO),
        row("R3", "δ_PZu", unit)
            .printed(0.171, 3)
            .chain(r.supplement * MICRO, 5e-3)
            .step(eq::tapped_supplement(2.0, 0.171)),
        row("R3", "Φ_K", "–")
            .printed(0.161, 3)
            .chain(r.load_factor, 5e-3)
            .step(eq::load_factor(0.363, 0.171, 2.95, 0.363)),
        row("R3", "n", "–")
            .printed(0.35, 2)
            .chain(r.introduction.expect("factor n"), 2e-2),
        row("R3", "Φ_n", "–")
            .printed(0.056, 3)
            .chain(r.factor_bolt, 1e-2)
            .step(0.35 * 0.16),
    ]
}

fn preload_rows(found: &Verification, stronger: &Verification) -> Vec<Row> {
    let preload = &found.preload;
    let term = eq::thread_term(PITCH, PITCH_DIAMETER, FRICTION);
    let permitted = |proof: f64| {
        eq::permitted_preload(
            STRESS_AREA,
            STRESS_DIAMETER,
            0.9,
            proof,
            PITCH_DIAMETER,
            term,
        ) * KILO
    };
    vec![
        row("R4", "F_Z", "N")
            .printed(2415.0, 0)
            .chain(preload.embedding_loss, 3e-3)
            .step(eq::embedding_loss(0.008, 2.95e-6, 0.363e-6)),
        row("R5", "F_Mmin", "N")
            .printed(26_921.0, 0)
            .chain(preload.required_min, 2e-3)
            .step(eq::min_assembly_preload(
                1000.0,
                (1.0 - 0.056) * AXIAL,
                2415.0,
                0.0,
            )),
        row("R6", "F_Mmax", "N")
            .printed(48_458.0, 0)
            .chain(preload.required_max, 2e-3)
            .step(1.8 * 26_921.0),
        row("R7", "F_Mzul 12.9", "kN")
            .printed(75.9, 1)
            .note("Tab. A1")
            .chain(stronger.preload.permitted * KILO, 5e-3)
            .step(permitted(1100.0)),
        row("R7", "F_Mzul 10.9", "kN")
            .printed(64.8, 1)
            .note("Tab. A1")
            .chain(preload.permitted * KILO, 5e-3)
            .step(permitted(940.0)),
    ]
}

fn stress_rows(found: &Verification) -> Vec<Row> {
    let checks = &found.checks;
    let thread = coarse(12.0).expect("M12");
    let term = eq::thread_term(PITCH, PITCH_DIAMETER, FRICTION);
    let own_term = eq::thread_term(thread.pitch, thread.d2, FRICTION);
    let moment = eq::thread_moment(found.preload.permitted, thread.d2, own_term);
    let modulus = eq::polar_modulus(thread.stress_diameter());
    vec![
        row("R8", "F_Smax", "N")
            .printed(66_194.0, 0)
            .chain(checks.bolt_load, 5e-3)
            .step(64_800.0 + 0.056 * AXIAL),
        row("R8", "σ_z,max", "N/mm²")
            .printed(785.2, 1)
            .chain(checks.bolt_load / thread.stress_area(), 5e-3)
            .step(66_194.0 / STRESS_AREA),
        row("R8", "M_G", "N·mm")
            .printed(58_700.0, 0)
            .chain(moment, 5e-3)
            .step(eq::thread_moment(64_800.0, PITCH_DIAMETER, term)),
        row("R8", "W_P", "mm³")
            .printed(218.0, 0)
            .chain(modulus, 2e-3)
            .step(eq::polar_modulus(STRESS_DIAMETER)),
        row("R8", "τ_max", "N/mm²")
            .printed(269.3, 1)
            .chain(moment / modulus, 5e-3)
            .step(58_700.0 / 218.0),
        row("R8", "σ_red,B", "N/mm²")
            .printed(819.0, 0)
            .chain(checks.working_stress, 5e-3)
            .step(eq::comparative_stress(785.2, 269.3, 0.5)),
        row("R8", "S_F", "–")
            .printed(1.15, 2)
            .chain(checks.yield_safety, 5e-3)
            .step(940.0 / 819.0),
        row("R9", "σ_a", "N/mm²")
            .printed(8.3, 1)
            .chain(checks.amplitude, 2e-2)
            .step(0.056 * AXIAL / (2.0 * STRESS_AREA)),
        row("R9", "σ_ASV", "N/mm²")
            .printed(48.9, 1)
            .chain(checks.fatigue_limit.expect("steel"), 2e-3)
            .step(eq::fatigue_limit_rolled_before(12.0)),
    ]
}

fn surface_rows(found: &Verification) -> Vec<Row> {
    let checks = &found.checks;
    let engagement = checks.engagement.expect("tapped thread joint");
    let area = circle_area(HEAD_BEARING) - circle_area(HOLE);
    let friction_diameter = (HEAD_BEARING + HOLE) / 2.0;
    vec![
        row("R10", "A_p", "mm²")
            .printed(90.0, 0)
            .chain(checks.bearings[0].area, 2e-3)
            .step(area),
        row("R10", "p_Mmax", "N/mm²")
            .printed(720.0, 0)
            .chain(checks.pressure_assembly, 5e-3)
            .step(64_800.0 / 90.0),
        row("R10", "S_p", "–")
            .printed(1.8, 1)
            .chain(checks.pressure_safety, 5e-3)
            .step(1300.0 / 720.0),
        row("R11", "R_S", "–")
            .printed(0.93, 2)
            .chain(engagement.strength_ratio, 5e-3)
            .step(eq::strength_ratio(
                12.0,
                PITCH_DIAMETER,
                10.106,
                PITCH,
                700.0,
                1040.0,
            )),
        row("R11", "m_eff", "mm")
            .printed(9.6, 1)
            .chain(engagement.required.expect("C_1"), 2e-2),
        row("R11", "m_eff,vorh", "mm")
            .printed(14.5, 1)
            .chain(engagement.available, 1e-9)
            .step(60.0 - CLAMP_LENGTH - 2.0 * PITCH),
        row("R13", "M_A", "N·m")
            .printed(108.0, 0)
            .note("Tab. A1")
            .chain(found.preload.torque * KILO, 1e-2)
            .step(
                eq::tightening_torque(
                    64_800.0,
                    PITCH,
                    PITCH_DIAMETER,
                    FRICTION,
                    friction_diameter,
                    FRICTION,
                ) * KILO,
            ),
    ]
}

fn rows() -> Vec<Row> {
    let found = verify(&piston()).expect("verification");
    let mut stronger = piston();
    stronger.fasteners[0].strength = StrengthClass::Class129;
    let stronger = verify(&stronger).expect("verification");
    let mut rows = resilience_rows(&found);
    rows.extend(preload_rows(&found, &stronger));
    rows.extend(stress_rows(&found));
    rows.extend(surface_rows(&found));
    rows
}

#[test]
fn b1_agrees_with_every_printed_value() {
    check(&rows());
}

#[test]
fn b1_page_shows_the_comparison() {
    agree("b1.md", &rows());
}
