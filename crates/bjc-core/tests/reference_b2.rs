// l10n: de
// BoltJointCheck - crates/bjc-core/tests/reference_b2.rs
// Every printed value of example B2 of VDI 2230 Blatt 1:2015-11 against the calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Example B2: rigid coupling of two halves of EN-GJL-250 with twelve
//! hexagon head bolts DIN EN ISO 4014 M16 - 10.9 and nuts on the pitch
//! circle D_t = 258 mm, torque 13 kN m held by friction. The chain is the
//! sample project; the step feeds the values the guideline prints into the
//! equation of BoltJointCheck. docs/validation/b2.md discusses every deviation.

mod reference;

use bjc_core::calc::rigid::distribute;
use bjc_core::calc::single::equations as eq;
use bjc_core::calc::single::{verify, Verification};
use bjc_core::data::thread::{circle_area, coarse};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use reference::{agree, check, row, Row};

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b2.bjc");

/// Printed values the steps start from.
const MODULUS: f64 = 2.05e5;
const PLATE_MODULUS: f64 = 1.1e5;
const NOMINAL_AREA: f64 = 201.06;
const CORE_AREA: f64 = 144.0;
const BEARING: f64 = 22.5;
const HOLE: f64 = 17.0;
const CHAMFER: f64 = 17.7;
const CLAMP_LENGTH: f64 = 60.0;
const FRICTION: f64 = 0.12;
const SHEAR: f64 = 8400.0;
/// Resiliences in 10^-6 mm/N, F_Q and F_Mzul in kN, the torque in N m.
const MICRO: f64 = 1e6;
const KILO: f64 = 1e-3;

fn coupling() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn resilience_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let pieces = &r.pieces;
    let bar = |length: f64, area: f64| eq::bar_resilience(length, MODULUS, area) * MICRO;
    let cone = eq::cone_resilience(BEARING, CLAMP_LENGTH / 2.0, HOLE, 0.598, PLATE_MODULUS);
    let base = coupling().fasteners[0].base_diameter;
    let unit = "10⁻⁶ mm/N";
    vec![
        row("R3", "δ_SK", unit)
            .printed(0.194, 3)
            .chain(pieces.head.resilience() * MICRO, 2e-3)
            .step(bar(0.5 * 16.0, NOMINAL_AREA)),
        row("R3", "δ_1", unit)
            .printed(1.019, 3)
            .chain(pieces.shank.resilience() * MICRO, 2e-3)
            .step(bar(42.0, NOMINAL_AREA)),
        row("R3", "δ_Gew", unit)
            .printed(0.61, 2)
            .chain(pieces.thread.resilience() * MICRO, 5e-3)
            .step(bar(18.0, CORE_AREA)),
        row("R3", "δ_GM", unit)
            .printed(0.426, 3)
            .chain(
                (pieces.engaged.resilience() + pieces.nut.resilience()) * MICRO,
                5e-3,
            )
            .step(bar(0.5 * 16.0, CORE_AREA) + bar(0.4 * 16.0, NOMINAL_AREA)),
        row("R3", "δ_S", unit)
            .printed(2.249, 3)
            .chain(r.bolt * MICRO, 2e-3)
            .step(0.194 + 1.019 + 0.61 + 0.426),
        row("R3", "β_L", "–")
            .printed(2.67, 2)
            .chain(r.clamp_length / r.bearing, 2e-3)
            .step(CLAMP_LENGTH / BEARING),
        row("R3", "y", "–")
            .printed(4.4, 1)
            .chain(base / r.bearing, 1e-3)
            .step(99.0 / BEARING),
        row("R3", "tan φ_D", "–")
            .printed(0.598, 3)
            .chain(r.cone_tangent, 1e-3)
            .step(eq::cone_tangent_through(2.67, 4.4)),
        row("R3", "D_A,Gr", "mm")
            .printed(58.4, 1)
            .chain(r.limit_diameter, 1e-3)
            .step(eq::limit_diameter(BEARING, 1.0, CLAMP_LENGTH, 0.598)),
        row("R3", "δ_P", unit)
            .printed(0.781, 3)
            .chain(r.parts * MICRO, 2e-3)
            .step(2.0 * cone * MICRO),
    ]
}

fn load_rows(found: &Verification) -> Vec<Row> {
    let preload = &found.preload;
    let (_, loads) = distribute(&coupling()).expect("rigid body model");
    vec![
        row("R0", "F_Qmax", "kN")
            .printed(8.4, 1)
            .chain(loads[0].shear_magnitude() * KILO, 1e-3)
            .step(2.0 * 13_000.0 / (12.0 * 0.258) * KILO),
        row("R2", "F_KQerf", "N")
            .printed(56_000.0, 0)
            .chain(preload.demands[0].clamp_required, 1e-3)
            .step(SHEAR / 0.15),
    ]
}

fn preload_rows(found: &Verification) -> Vec<Row> {
    let preload = &found.preload;
    let thread = coarse(16.0).expect("M16");
    let term = eq::thread_term(thread.pitch, thread.d2, FRICTION);
    let permitted = eq::permitted_preload(
        thread.stress_area(),
        thread.stress_diameter(),
        0.9,
        940.0,
        thread.d2,
        term,
    );
    vec![
        row("R4", "F_Z", "N")
            .printed(3630.0, 0)
            .chain(preload.embedding_loss, 2e-3)
            .step(eq::embedding_loss(0.011, 2.249e-6, 0.781e-6)),
        row("R5", "F_Mmin", "N")
            .printed(59_630.0, 0)
            .chain(preload.required_min, 1e-3)
            .step(eq::min_assembly_preload(56_000.0, 0.0, 3630.0, 0.0)),
        row("R6", "F_Mmax", "N")
            .printed(95_408.0, 0)
            .chain(preload.required_max, 1e-3)
            .step(1.6 * 59_630.0),
        row("R7", "F_Mzul", "kN")
            .printed(118.8, 1)
            .note("Tab. A1")
            .chain(preload.permitted * KILO, 5e-3)
            .step(permitted * KILO),
    ]
}

fn check_rows(found: &Verification) -> Vec<Row> {
    let checks = &found.checks;
    let shear = checks.shear.as_ref().expect("transverse load");
    let thread = coarse(16.0).expect("M16");
    let (_, slip) = checks.slip.expect("transverse load");
    let torque = eq::tightening_torque(
        118_800.0,
        thread.pitch,
        thread.d2,
        FRICTION,
        (BEARING + CHAMFER) / 2.0,
        FRICTION,
    );
    vec![
        row("R10", "A_pmin", "mm²")
            .printed(151.5, 1)
            .chain(checks.bearings[0].area, 2e-3)
            .step(circle_area(BEARING) - circle_area(CHAMFER)),
        row("R10", "p_Mmax", "N/mm²")
            .printed(784.0, 0)
            .chain(checks.pressure_assembly, 2e-3)
            .step(118_800.0 / 151.5),
        row("R12", "F_KRmin", "N")
            .printed(70_620.0, 0)
            .chain(found.preload.demands[0].clamp_residual, 5e-3)
            .step(118_800.0 / 1.6 - 3630.0),
        row("R12", "S_G", "–")
            .printed(1.26, 2)
            .chain(slip, 5e-3)
            .step(70_620.0 / 56_000.0),
        row("R12", "τ_Qmax", "N/mm²")
            .printed(41.8, 1)
            .chain(shear.stress, 1e-3)
            .step(SHEAR / NOMINAL_AREA),
        row("R12", "τ_B", "N/mm²")
            .printed(620.0, 0)
            .chain(shear.strength, 1e-9)
            .step(0.62 * 1000.0),
        row("R13", "M_A", "N·m")
            .printed(302.0, 0)
            .note("Tab. A1")
            .chain(found.preload.torque * KILO, 1e-2)
            .step(torque * KILO),
    ]
}

fn rows() -> Vec<Row> {
    let found = verify(&coupling()).expect("verification");
    let mut rows = load_rows(&found);
    rows.extend(resilience_rows(&found));
    rows.extend(preload_rows(&found));
    rows.extend(check_rows(&found));
    rows
}

#[test]
fn b2_agrees_with_every_printed_value() {
    check(&rows());
}

#[test]
fn b2_page_shows_the_comparison() {
    agree("b2.md", &rows());
}
