// l10n: de
// BoltJointCheck - crates/bjc-core/tests/reference_b5.rs
// Every printed value of example B5 of VDI 2230 Blatt 1:2015-11 against the calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Example B5: cylinder cover of E295 with fifteen socket head bolts
//! DIN EN ISO 4762 M20 x 60 - 10.9 in a tapped thread joint, eccentrically
//! clamped and loaded by the inner pressure 20 N/mm^2 at most and
//! 6 N/mm^2 at least. The chain is the sample project; the step feeds the
//! values the guideline prints into the equation of BoltJointCheck.
//! docs/validation/b5.md discusses every deviation.

mod reference;

use std::f64::consts::PI;

use bjc_core::assembly::StrengthClass;
use bjc_core::calc::single::equations as eq;
use bjc_core::calc::single::equations_eccentric as eqx;
use bjc_core::calc::single::{verify, Verification};
use bjc_core::data::thread::{circle_area, coarse};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use reference::{agree, check, row, Row};

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b5.bjc");

/// Printed values the steps start from.
const MODULUS: f64 = 2.05e5;
const DIAMETER: f64 = 20.0;
const BEARING: f64 = 28.87;
const HOLE: f64 = 22.0;
const PITCH: f64 = 2.5;
const PITCH_DIAMETER: f64 = 18.37;
const CORE_DIAMETER: f64 = 16.93;
const CORE_AREA: f64 = 225.2;
const STRESS_AREA: f64 = 245.0;
const STRESS_DIAMETER: f64 = 17.635;
const CLAMP_LENGTH: f64 = 35.0;
const OUTER: f64 = 39.1;
const OFFSET: f64 = -1.7;
const LEVER: f64 = 24.0;
const EDGE: f64 = 13.8;
const AXIAL: f64 = 20_530.0;
const AXIAL_MIN: f64 = 6160.0;
const FRICTION: f64 = 0.1;
/// Resiliences in 10^-6 mm/N, bending resiliences in 10^-8 1/(N mm),
/// stresses per force in 10^-3 1/mm^2, forces of R7 in kN, torque in N m.
const MICRO: f64 = 1e6;
const BENDING: f64 = 1e8;
const MILLI: f64 = 1e3;
const KILO: f64 = 1e-3;

fn cover() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn inertia(diameter: f64) -> f64 {
    PI / 64.0 * diameter.powi(4)
}

fn layout_rows(found: &Verification) -> Vec<Row> {
    let eccentric = found.eccentric.expect("eccentric");
    let layout = eccentric.layout;
    let demand = &found.preload.demands[found.preload.governing];
    let opening = eqx::opening_per_force([OFFSET, LEVER], EDGE, 843.0, 109_875.0);
    vec![
        row("R2", "F_A", "kN")
            .printed(20.53, 2)
            .chain(demand.axial * KILO, 1e-3)
            .step(20.0 * PI / 4.0 * 140.0 * 140.0 / 15.0 * KILO),
        row("R2", "u", "mm")
            .printed(EDGE, 1)
            .chain(layout.edge, 1e-9)
            .step(15.5 + OFFSET),
        row("R2", "A_D", "mm²")
            .printed(843.0, 0)
            .chain(layout.area, 2e-3)
            .step(eqx::segment_area([72.0, 105.0], 15.0, HOLE)),
        row("R2", "I_BT", "mm⁴")
            .printed(109_875.0, 0)
            .chain(layout.inertia, 2e-3)
            .step(eqx::segment_inertia(36.7, [72.0, 105.0], 87.5)),
        row("R2", "F_Kerf", "kN")
            .printed(68.13, 2)
            .chain(demand.clamp_required * KILO, 2e-3)
            .step(opening * AXIAL * KILO),
    ]
}

fn bolt_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let p = &r.pieces;
    let nominal = circle_area(DIAMETER);
    let bar = |length: f64, area: f64| eq::bar_resilience(length, MODULUS, area) * MICRO;
    let bend = |length: f64, diameter: f64| {
        eq::bar_resilience(length, MODULUS, inertia(diameter)) * BENDING
    };
    let unit = "10⁻⁶ mm/N";
    let bending = "10⁻⁸ 1/(N·mm)";
    let substitute = r.bolt_bending * MODULUS * inertia(coarse(DIAMETER).expect("M20").d3);
    vec![
        row("R3", "δ_SK", unit)
            .printed(0.124, 3)
            .chain(p.head.resilience() * MICRO, 5e-3)
            .step(bar(0.4 * DIAMETER, nominal)),
        row("R3", "δ_1", unit)
            .printed(0.116, 3)
            .chain(p.shank.resilience() * MICRO, 5e-3)
            .step(bar(7.5, nominal)),
        row("R3", "δ_Gew", unit)
            .printed(0.598, 3)
            .note("nicht nachrechenbar")
            .chain(p.thread.resilience() * MICRO, 5e-3)
            .step(bar(27.5, CORE_AREA)),
        row("R3", "δ_G", unit)
            .printed(0.217, 3)
            .chain(p.engaged.resilience() * MICRO, 5e-3)
            .step(bar(0.5 * DIAMETER, CORE_AREA)),
        row("R3", "δ_M", unit)
            .printed(0.104, 3)
            .note("nicht nachrechenbar")
            .chain(p.nut.resilience() * MICRO, 2e-2)
            .step(bar(0.33 * DIAMETER, nominal)),
        row("R3", "δ_S", unit)
            .printed(1.157, 3)
            .note("nicht nachrechenbar")
            .chain(r.bolt * MICRO, 2e-3)
            .step(0.124 + 0.116 + 0.598 + 0.217 + 0.104),
        row("R3", "β_SK", bending)
            .printed(0.497, 3)
            .chain(p.head.bending() * BENDING, 5e-3)
            .step(bend(0.4 * DIAMETER, DIAMETER)),
        row("R3", "β_1", bending)
            .printed(0.466, 3)
            .chain(p.shank.bending() * BENDING, 5e-3)
            .step(bend(7.5, DIAMETER)),
        row("R3", "β_Gew", bending)
            .printed(3.35, 2)
            .note("nicht nachrechenbar")
            .chain(p.thread.bending() * BENDING, 1e-2)
            .step(bend(27.5, CORE_DIAMETER)),
        row("R3", "β_G", bending)
            .printed(1.21, 2)
            .chain(p.engaged.bending() * BENDING, 5e-3)
            .step(bend(0.5 * DIAMETER, CORE_DIAMETER)),
        row("R3", "β_M", bending)
            .printed(0.41, 2)
            .chain(p.nut.bending() * BENDING, 5e-3)
            .step(bend(0.33 * DIAMETER, DIAMETER)),
        row("R3", "β_S", bending)
            .printed(5.93, 2)
            .chain(r.bolt_bending * BENDING, 5e-3)
            .step(0.497 + 0.466 + 3.35 + 1.21 + 0.41),
        row("R3", "l_ers", "mm")
            .printed(48.7, 1)
            .note("nicht nachrechenbar")
            .chain(substitute, 1e-2)
            .step(5.93e-8 * MODULUS * inertia(CORE_DIAMETER)),
    ]
}

fn plate_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let solid = &r.solid;
    let cone_height = (solid.outer - solid.bearing) / (2.0 * solid.tangent);
    let sleeve_height = r.clamp_length - cone_height;
    let chain_cone = eq::cone_resilience(
        solid.bearing,
        cone_height,
        solid.hole,
        solid.tangent,
        MODULUS,
    );
    let chain_sleeve = eq::sleeve_resilience(sleeve_height, solid.outer, solid.hole, MODULUS);
    let unit = "10⁻⁶ mm/N";
    vec![
        row("R3", "β_L", "–")
            .printed(1.212, 3)
            .chain(r.clamp_length / r.bearing, 1e-3)
            .step(CLAMP_LENGTH / BEARING),
        row("R3", "y", "–")
            .printed(3.02, 2)
            .chain(cover().fasteners[0].base_diameter / r.bearing, 2e-3)
            .step(87.1 / BEARING),
        row("R3", "tan φ_E", "–")
            .printed(0.564, 3)
            .chain(r.cone_tangent, 1e-3)
            .step(eq::cone_tangent_tapped(1.212, 3.02)),
        row("R3", "D_A,Gr", "mm")
            .printed(68.3, 1)
            .chain(r.limit_diameter, 1e-3)
            .step(eq::limit_diameter(BEARING, 2.0, CLAMP_LENGTH, 0.564)),
        row("R3", "l_V", "mm")
            .printed(9.07, 2)
            .chain(cone_height, 1e-3)
            .step((OUTER - BEARING) / (2.0 * 0.564)),
        row("R3", "δ_P,V", unit)
            .printed(0.0917, 4)
            .note("nicht nachrechenbar")
            .chain(chain_cone * MICRO, 1e-2)
            .step(eq::cone_resilience(BEARING, 9.07, HOLE, 0.564, MODULUS) * MICRO),
        row("R3", "δ_P,H", unit)
            .printed(0.1541, 4)
            .chain(chain_sleeve * MICRO, 2e-3)
            .step(eq::sleeve_resilience(25.93, OUTER, HOLE, MODULUS) * MICRO),
        row("R3", "δ_P", unit)
            .printed(0.2458, 4)
            .chain(r.parts * MICRO, 2e-3)
            .step(0.0917 + 0.1541),
    ]
}

fn bending_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let e = found.eccentric.expect("eccentric");
    let solid = &r.solid;
    let cone_height = (solid.outer - solid.bearing) / (2.0 * solid.tangent);
    let ends = [solid.bearing, solid.outer];
    let chain_cone = |offset: f64| eqx::cone_inertia(cone_height, solid.tangent, ends, offset);
    let printed_ends = [BEARING, OUTER];
    let cone = |offset: f64| eqx::cone_inertia(9.07, 0.564, printed_ends, offset);
    let sleeve = e.layout.breadth.min(r.limit_diameter);
    let bending = CLAMP_LENGTH / (MODULUS * 112_869.0);
    let unit = "10⁻⁶ mm/N";
    vec![
        row("R3", "I_Bers,V", "mm⁴")
            .printed(60_565.0, 0)
            .note("Faktor 0,147")
            .chain(chain_cone(0.0), 5e-3)
            .step(cone(0.0)),
        row("R3", "I_Bers,Ve", "mm⁴")
            .printed(64_035.0, 0)
            .chain(chain_cone(e.layout.offset), 5e-3)
            .step(60_565.0 + cone(OFFSET) - cone(0.0)),
        row("R3", "I_Bers,H", "mm⁴")
            .printed(153_930.0, 0)
            .chain(eqx::sleeve_inertia(sleeve, e.layout.width), 1e-3)
            .step(eqx::sleeve_inertia(51.4, 33.0)),
        row("R3", "I_Bers", "mm⁴")
            .printed(112_869.0, 0)
            .chain(e.body.inertia, 5e-3)
            .step(eqx::series_inertia(&[[9.07, 64_035.0], [25.93, 153_930.0]])),
        row("R9", "Ī_Bers", "mm⁴")
            .printed(101_370.0, 0)
            .chain(e.body.inertia_net, 5e-3)
            .step(112_869.0 - inertia(HOLE)),
        row("R3", "δ*_P", unit)
            .printed(0.250, 3)
            .chain(e.parts_clamping * MICRO, 3e-3)
            .step(eqx::eccentric_resilience(0.2458e-6, [OFFSET, OFFSET], bending) * MICRO),
        row("R3", "δ**_P", unit)
            .printed(0.184, 3)
            .chain(e.parts_loading * MICRO, 3e-3)
            .step(eqx::eccentric_resilience(0.2458e-6, [LEVER, OFFSET], bending) * MICRO),
        row("R3", "n", "–")
            .printed(0.28, 2)
            .chain(r.introduction.expect("factor n"), 1e-2),
        row("R3", "δ_PZu", unit)
            .printed(0.104, 3)
            .chain(r.supplement * MICRO, 2e-2)
            .step(eq::tapped_supplement(2.0, 0.104)),
        row("R3", "Φ*_en", "–")
            .printed(0.057, 3)
            .chain(r.factor_bolt, 1e-2)
            .step(0.28 * eq::load_factor(0.184, 0.104, 1.157, 0.250)),
    ]
}

fn preload_rows(found: &Verification, weaker: &Verification) -> Vec<Row> {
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
            .printed(5703.0, 0)
            .chain(preload.embedding_loss, 2e-3)
            .step(eq::embedding_loss(0.008, 1.157e-6, 0.2458e-6)),
        row("R5", "F_Mmin", "N")
            .printed(93_193.0, 0)
            .chain(preload.required_min, 2e-3)
            .step(eq::min_assembly_preload(
                68_130.0,
                (1.0 - 0.057) * AXIAL,
                5703.0,
                0.0,
            )),
        row("R6", "F_Mmax", "N")
            .printed(158_428.0, 0)
            .chain(preload.required_max, 2e-3)
            .step(1.7 * 93_193.0),
        row("R7", "F_Mzul 8.8", "kN")
            .printed(134.0, 0)
            .note("Tab. A1")
            .chain(weaker.preload.permitted * KILO, 5e-3)
            .step(permitted(660.0)),
        row("R7", "F_Mzul 10.9", "kN")
            .printed(190.0, 0)
            .note("Tab. A1")
            .chain(preload.permitted * KILO, 5e-3)
            .step(permitted(940.0)),
    ]
}

fn stress_rows(found: &Verification) -> Vec<Row> {
    let checks = &found.checks;
    let e = found.eccentric.expect("eccentric");
    let thread = coarse(DIAMETER).expect("M20");
    let own_term = eq::thread_term(thread.pitch, thread.d2, FRICTION);
    let moment = eq::thread_moment(found.preload.permitted, thread.d2, own_term);
    let modulus = eq::polar_modulus(thread.stress_diameter());
    let term = eq::thread_term(PITCH, PITCH_DIAMETER, FRICTION);
    let core = inertia(CORE_DIAMETER);
    let ratio = (CLAMP_LENGTH / 101_370.0) / (48.7 / core);
    let per_force = eqx::bending_stress_per_force(
        0.057,
        [OFFSET, LEVER],
        ratio,
        [STRESS_DIAMETER, STRESS_AREA],
        core,
    );
    let axial = found.preload.demands[found.preload.governing].axial;
    let per_milli = "10⁻³ 1/mm²";
    vec![
        row("R8", "F_Smax", "N")
            .printed(191_170.0, 0)
            .chain(checks.bolt_load, 5e-3)
            .step(190_000.0 + 0.057 * AXIAL),
        row("R8", "σ_z,max", "N/mm²")
            .printed(780.3, 1)
            .chain(checks.bolt_load / thread.stress_area(), 5e-3)
            .step(191_170.0 / STRESS_AREA),
        row("R8", "M_G", "N·mm")
            .printed(277_163.0, 0)
            .chain(moment, 5e-3)
            .step(eq::thread_moment(190_000.0, PITCH_DIAMETER, term)),
        row("R8", "W_P", "mm³")
            .printed(1077.0, 0)
            .chain(modulus, 5e-3)
            .step(eq::polar_modulus(STRESS_DIAMETER)),
        row("R8", "τ_max", "N/mm²")
            .printed(257.3, 1)
            .chain(moment / modulus, 5e-3)
            .step(277_163.0 / 1077.0),
        row("R8", "σ_red,B", "N/mm²")
            .printed(811.5, 1)
            .chain(checks.working_stress, 4e-2)
            .step(eq::comparative_stress(780.3, 257.3, 0.5)),
        row("R8", "S_F", "–")
            .printed(1.16, 2)
            .chain(checks.yield_safety, 4e-2)
            .step(940.0 / 811.5),
        row("R9", "σ_SAb/F_A", per_milli)
            .printed(1.734, 3)
            .chain(e.stress(1.0) * MILLI, 1e-2)
            .step(per_force * MILLI),
        row("R9", "σ_SAbo", "N/mm²")
            .printed(35.6, 1)
            .chain(e.stress(axial), 1e-2)
            .step(1.734e-3 * AXIAL),
        row("R9", "σ_SAbu", "N/mm²")
            .printed(10.7, 1)
            .chain(e.stress(axial) * 0.3, 1e-2)
            .step(1.734e-3 * AXIAL_MIN),
        row("R9", "σ_ab", "N/mm²")
            .printed(12.5, 1)
            .chain(checks.amplitude, 1e-2)
            .step((35.6 - 10.7) / 2.0),
        row("R9", "σ_ASV", "N/mm²")
            .printed(44.6, 1)
            .chain(checks.fatigue_limit.expect("steel"), 1e-3)
            .step(eq::fatigue_limit_rolled_before(DIAMETER)),
        row("R9", "S_D", "–")
            .printed(3.56, 2)
            .chain(checks.fatigue_safety.expect("alternating stress"), 1e-2)
            .step(44.6 / 12.5),
    ]
}

fn surface_rows(found: &Verification) -> Vec<Row> {
    let checks = &found.checks;
    let engagement = checks.engagement.expect("tapped thread joint");
    let friction_diameter = (BEARING + HOLE) / 2.0;
    vec![
        row("R10", "A_pmin", "mm²")
            .printed(274.5, 1)
            .chain(checks.bearings[0].area, 1e-3)
            .step(circle_area(BEARING) - circle_area(HOLE)),
        row("R10", "p_Mmax", "N/mm²")
            .printed(692.2, 1)
            .chain(checks.pressure_assembly, 5e-3)
            .step(190_000.0 / 274.5),
        row("R10", "S_p", "–")
            .printed(1.03, 2)
            .chain(checks.pressure_safety, 1e-2)
            .step(710.0 / 692.2),
        row("R11", "R_S", "–")
            .printed(0.61, 2)
            .chain(engagement.strength_ratio, 5e-3)
            .step(eq::strength_ratio(
                DIAMETER, 18.376, 17.294, PITCH, 470.0, 1040.0,
            )),
        row("R11", "m_eff", "mm")
            .printed(18.0, 0)
            .chain(engagement.required.expect("C_1"), 0.2),
        row("R11", "m_eff,vorh", "mm")
            .printed(20.0, 0)
            .chain(engagement.available, 1e-9)
            .step(60.0 - CLAMP_LENGTH - 2.0 * PITCH),
        row("R13", "M_A", "N·m")
            .printed(517.0, 0)
            .note("Tab. A1")
            .chain(found.preload.torque * KILO, 1e-2)
            .step(
                eq::tightening_torque(
                    190_000.0,
                    PITCH,
                    18.376,
                    FRICTION,
                    friction_diameter,
                    FRICTION,
                ) * KILO,
            ),
    ]
}

fn rows() -> Vec<Row> {
    let found = verify(&cover()).expect("verification");
    let mut weaker = cover();
    weaker.fasteners[0].strength = StrengthClass::Class88;
    let weaker = verify(&weaker).expect("verification");
    let mut rows = layout_rows(&found);
    rows.extend(bolt_rows(&found));
    rows.extend(plate_rows(&found));
    rows.extend(bending_rows(&found));
    rows.extend(preload_rows(&found, &weaker));
    rows.extend(stress_rows(&found));
    rows.extend(surface_rows(&found));
    rows
}

#[test]
fn b5_agrees_with_every_printed_value() {
    check(&rows());
}

#[test]
fn b5_page_shows_the_comparison() {
    agree("b5.md", &rows());
}
