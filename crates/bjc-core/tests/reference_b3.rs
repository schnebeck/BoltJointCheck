// l10n: de
// BoltJointCheck - crates/bjc-core/tests/reference_b3.rs
// Every printed value of example B3 of VDI 2230 Blatt 1:2015-11 against the calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Example B3: flywheel on a crankshaft, held by a hollow central bolt
//! M27x2 of class 8.8 that transmits the torque M_Y = 110 N m by friction.
//! The chain is the sample project; the step feeds the values the
//! guideline prints into the equation of BoltJointCheck. docs/validation/b3.md
//! discusses every deviation.

mod reference;

use std::f64::consts::PI;

use bjc_core::calc::single::bearing::Face;
use bjc_core::calc::single::equations as eq;
use bjc_core::calc::single::{verify, Verification};
use bjc_core::data::thread::{circle_area, fine, Thread};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use reference::{agree, check, row, Row};

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b3.bjc");

/// Printed values the steps start from.
const MODULUS: f64 = 2.05e5;
const PLATE_MODULUS: f64 = 2.1e5;
const DIAMETER: f64 = 27.0;
const SHANK: f64 = 24.0;
const BORE: f64 = 16.0;
const CORE_DIAMETER: f64 = 24.546;
const PITCH: f64 = 2.0;
const PITCH_DIAMETER: f64 = 25.7;
const BEARING: f64 = 36.0;
const WASHER_INNER: f64 = 28.0;
const HOLE: f64 = 29.0;
const OUTER: f64 = 48.0;
const BASE: f64 = 72.0;
const CLAMP_LENGTH: f64 = 16.0;
const TORQUE: f64 = 110_000.0;
const FRICTION_RADIUS: f64 = 19.5;
const PROOF: f64 = 660.0;
/// Resiliences in 10^-6 mm/N, forces in kN, the torque in N m.
const MICRO: f64 = 1e6;
const KILO: f64 = 1e-3;

fn flywheel() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn thread() -> Thread {
    fine(DIAMETER, PITCH).expect("M27x2")
}

fn ring(diameter: f64, bore: f64) -> f64 {
    circle_area(diameter) - circle_area(bore)
}

fn bar(length: f64, area: f64) -> f64 {
    eq::bar_resilience(length, MODULUS, area) * MICRO
}

fn resilience_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let pieces = &r.pieces;
    let demand = &found.preload.demands[found.preload.governing];
    let unit = "10⁻⁶ mm/N";
    let threaded = pieces.engaged.resilience() + pieces.nut.resilience();
    vec![
        row("R2", "F_KQerf", "kN")
            .printed(56.4, 1)
            .chain(demand.clamp_friction * KILO, 1e-3)
            .step(TORQUE / (1.0 * FRICTION_RADIUS * 0.1) * KILO),
        row("R3", "δ_SK", unit)
            .printed(0.17727, 5)
            .chain(pieces.head.resilience() * MICRO, 1e-3)
            .step(bar(0.5 * DIAMETER, ring(DIAMETER, BORE))),
        row("R3", "δ_i", unit)
            .printed(0.3105, 4)
            .chain(pieces.sections[0].resilience() * MICRO, 1e-3)
            .step(bar(CLAMP_LENGTH, ring(SHANK, BORE))),
        row("R3", "δ_GM", unit)
            .printed(0.31789, 5)
            .chain(threaded * MICRO, 1e-3)
            .step(
                bar(0.5 * DIAMETER, ring(CORE_DIAMETER, BORE))
                    + bar(0.33 * DIAMETER, circle_area(DIAMETER)),
            ),
        row("R3", "δ_S", unit)
            .printed(0.80566, 5)
            .chain(r.bolt * MICRO, 1e-3)
            .step(0.17727 + 0.3105 + 0.31789),
    ]
}

fn plate_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let cone_height = (OUTER - BEARING) / (2.0 * 0.4712);
    // The printed delta_P follows with E = 2.1e5 instead of the printed
    // 2.05e5.
    let cone = eq::cone_resilience(BEARING, cone_height, HOLE, 0.4712, PLATE_MODULUS);
    let sleeve = eq::sleeve_resilience(CLAMP_LENGTH - cone_height, OUTER, HOLE, PLATE_MODULUS);
    vec![
        row("R3", "β_L", "–")
            .printed(0.444, 3)
            .chain(r.clamp_length / r.bearing, 2e-3)
            .step(CLAMP_LENGTH / BEARING),
        row("R3", "tan φ_E", "–")
            .printed(0.4712, 4)
            .chain(r.cone_tangent, 1e-3)
            .step(eq::cone_tangent_tapped(0.444, BASE / BEARING)),
        row("R3", "D_A,Gr", "mm")
            .printed(51.08, 2)
            .chain(r.limit_diameter, 1e-3)
            .step(eq::limit_diameter(BEARING, 2.0, CLAMP_LENGTH, 0.4712)),
        row("R3", "δ_P", "10⁻⁶ mm/N")
            .printed(0.1055, 4)
            .note("mit E = 2,1 · 10⁵")
            .chain(r.parts * MICRO, 3e-2)
            .step((cone + sleeve) * MICRO),
    ]
}

fn preload_rows(found: &Verification) -> Vec<Row> {
    let preload = &found.preload;
    let term = eq::thread_term(PITCH, PITCH_DIAMETER, 0.12);
    let area = ring(SHANK, BORE);
    let plastic = eq::plastic_diameter(SHANK, BORE);
    let permitted = eq::permitted_preload(251.0, plastic, 0.9, PROOF, PITCH_DIAMETER, term);
    vec![
        row("R4", "F_Z", "kN")
            .printed(13.7, 1)
            .chain(preload.embedding_loss * KILO, 2e-3)
            .step(eq::embedding_loss(0.0125, 0.80566e-6, 0.10557e-6) * KILO),
        row("R5", "F_Mmin", "kN")
            .printed(70.1, 1)
            .chain(preload.required_min * KILO, 2e-3)
            .step(eq::min_assembly_preload(56.4, 0.0, 13.7, 0.0)),
        row("R6", "F_Mmax", "kN")
            .printed(112.2, 1)
            .chain(preload.required_max * KILO, 2e-3)
            .step(1.6 * 70.1),
        row("R7", "A_0", "mm²")
            .printed(251.0, 0)
            .chain(
                flywheel().fasteners[0].smallest_section(&thread()).area(),
                2e-3,
            )
            .step(area),
        row("R7", "F_Mzul", "kN")
            .printed(140.3, 1)
            .chain(preload.permitted * KILO, 2e-3)
            .step(permitted * KILO),
    ]
}

fn surface_rows(found: &Verification) -> Vec<Row> {
    let checks = &found.checks;
    let washer = checks
        .bearings
        .iter()
        .find(|bearing| bearing.face == Face::HeadOnWasher)
        .expect("head on the washer");
    vec![
        row("R10", "A_p", "mm²")
            .printed(402.1, 1)
            .chain(washer.area, 1e-3)
            .step(ring(BEARING, WASHER_INNER)),
        row("R10", "p_Mmax", "N/mm²")
            .printed(348.9, 1)
            .chain(washer.pressure_assembly, 2e-3)
            .step(140_300.0 / 402.1),
        row("R10", "S_p", "–")
            .printed(2.0, 1)
            .chain(washer.safety, 2e-2)
            .step(710.0 / 348.9),
    ]
}

fn engagement_rows(found: &Verification) -> Vec<Row> {
    let engagement = found.checks.engagement.expect("tapped thread joint");
    let shear = (PITCH / 2.0 + (25.493 - 25.21) * (PI / 6.0).tan()) * PI * 26.682;
    // BoltJointCheck compares m_eff = m_ges - 2P with the engaged length less 2P.
    const SUPPLEMENT: f64 = 2.0 * PITCH;
    let printed = 140_300.0 * PITCH / (1.0 * 1.1 * 540.0 * shear) + 1.2 * PITCH;
    vec![
        row("R11", "R_S", "–")
            .printed(1.52, 2)
            .chain(engagement.strength_ratio, 1e-2)
            .step(eq::strength_ratio(
                DIAMETER,
                PITCH_DIAMETER,
                24.83,
                PITCH,
                1000.0,
                830.0,
            )),
        row("R11", "m_ges", "mm")
            .printed(7.25, 2)
            .note("π · D_1max, m_Zu = 2P")
            .chain(engagement.required.expect("C_1") + SUPPLEMENT, 0.3)
            .step(printed),
        row("R11", "m_ges,vorh", "mm")
            .printed(18.5, 1)
            .note("ohne Fase")
            .chain(engagement.available + SUPPLEMENT, 0.1)
            .step(20.0 - 1.5),
    ]
}

fn slip_rows(found: &Verification) -> Vec<Row> {
    let demand = &found.preload.demands[found.preload.governing];
    let slip = found.checks.slip.expect("torque in the interface").1;
    let friction_diameter = (BEARING + WASHER_INNER) / 2.0;
    vec![
        row("R12", "F_KRmin", "kN")
            .printed(74.0, 0)
            .chain(demand.clamp_residual * KILO, 2e-3)
            .step(140.3 / 1.6 - 13.7),
        row("R12", "S_G", "–")
            .printed(1.31, 2)
            .chain(slip, 5e-3)
            .step(74.0 / 56.4),
        row("R13", "M_A", "N·m")
            .printed(520.0, 0)
            .chain(found.preload.torque * KILO, 3e-3)
            .step(
                eq::tightening_torque(
                    140_300.0,
                    PITCH,
                    PITCH_DIAMETER,
                    0.12,
                    friction_diameter,
                    0.1,
                ) * KILO,
            ),
    ]
}

fn rows() -> Vec<Row> {
    let found = verify(&flywheel()).expect("verification");
    let mut rows = resilience_rows(&found);
    rows.extend(plate_rows(&found));
    rows.extend(preload_rows(&found));
    rows.extend(surface_rows(&found));
    rows.extend(engagement_rows(&found));
    rows.extend(slip_rows(&found));
    rows
}

#[test]
fn b3_agrees_with_every_printed_value() {
    check(&rows());
}

#[test]
fn b3_page_shows_the_comparison() {
    agree("b3.md", &rows());
}
