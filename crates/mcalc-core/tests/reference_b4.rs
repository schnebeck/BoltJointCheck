// l10n: de
// MCalc - crates/mcalc-core/tests/reference_b4.rs
// Every printed value of example B4 of VDI 2230 Blatt 1:2015-11 against the calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Example B4: connecting rod bearing cap of Cq 45, eccentrically clamped
//! and loaded, with a waisted bolt M8 of class 12.9 and a centring collar,
//! tightened angle-controlled beyond the yield point. The chain is the
//! sample project; the step feeds the values the guideline prints into the
//! equation of MCalc. docs/validation/b4.md discusses every deviation.

mod reference;

use std::f64::consts::PI;

use mcalc_core::calc::single::bearing::Face;
use mcalc_core::calc::single::equations as eq;
use mcalc_core::calc::single::equations_eccentric as eqx;
use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::data::thread::{circle_area, coarse};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use reference::{agree, check, row, Row};

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b4.mcalc");

/// Printed values the steps start from.
const BOLT_MODULUS: f64 = 2.1e5;
const MODULUS: f64 = 2.05e5;
const DIAMETER: f64 = 8.0;
const WAIST: f64 = 5.82;
const WAIST_AREA: f64 = 26.6;
const COLLAR: f64 = 9.0;
const CORE_DIAMETER: f64 = 6.466;
const PITCH: f64 = 1.25;
const PITCH_DIAMETER: f64 = 7.188;
const STRESS_DIAMETER: f64 = 6.827;
const STRESS_AREA: f64 = 36.6;
const BEARING: f64 = 12.3;
const NUT_BEARING: f64 = 11.6;
const HOLE: f64 = 9.0;
const OUTER: f64 = 18.6;
const CLAMP_LENGTH: f64 = 45.0;
const OFFSET: f64 = 0.5;
const LEVER: f64 = 9.6;
const EDGE: f64 = 6.0;
const AXIAL: f64 = 5000.0;
const PROOF: f64 = 1100.0;
const HARDENING: f64 = 1.15;
const FRICTION_MIN: f64 = 0.08;
const FRICTION_MAX: f64 = 0.14;
const LIMIT_PRESSURE: f64 = 990.0;
/// Resiliences in 10^-6 mm/N, forces of Table A2 in kN.
const MICRO: f64 = 1e6;
const KILO: f64 = 1e-3;

fn cap() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn inertia(diameter: f64) -> f64 {
    PI / 64.0 * diameter.powi(4)
}

/// The sections of the bolt from the head: length and diameter.
fn sections() -> [[f64; 2]; 7] {
    [
        [0.5 * DIAMETER, DIAMETER],
        [22.0, WAIST],
        [6.0, COLLAR],
        [15.0, WAIST],
        [2.0, CORE_DIAMETER],
        [0.5 * DIAMETER, CORE_DIAMETER],
        [0.4 * DIAMETER, DIAMETER],
    ]
}

fn load_rows(found: &Verification) -> Vec<Row> {
    let layout = found.eccentric.expect("eccentric").layout;
    let demand = &found.preload.demands[found.preload.governing];
    let opening = eqx::opening_per_force([OFFSET, LEVER], EDGE, 208.4, 3600.0);
    vec![
        row("R2", "I_BT", "mm⁴")
            .printed(3600.0, 0)
            .chain(layout.inertia, 1e-9)
            .step(eqx::sleeve_inertia(25.0, 12.0)),
        row("R2", "F_KQ", "N")
            .printed(16_267.0, 0)
            .chain(demand.clamp_friction, 1e-4)
            .step(2440.0 / 0.15),
        row("R2", "F_KA", "N")
            .printed(13_465.0, 0)
            .chain(demand.clamp_opening, 2e-3)
            .step(opening * AXIAL),
        row("R2", "F_Kerf", "N")
            .printed(16_267.0, 0)
            .chain(demand.clamp_required, 1e-4)
            .step(16_267.0_f64.max(13_465.0)),
    ]
}

fn bolt_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let compliance: f64 = sections()
        .iter()
        .map(|[length, diameter]| eq::bar_resilience(*length, BOLT_MODULUS, circle_area(*diameter)))
        .sum();
    let core = coarse(DIAMETER).expect("M8").d3;
    let substitute: f64 = sections()
        .iter()
        .map(|[length, diameter]| length * (CORE_DIAMETER / diameter).powi(4))
        .sum();
    vec![
        row("R3", "δ_S", "10⁻⁶ mm/N")
            .printed(8.62, 2)
            .chain(r.bolt * MICRO, 2e-3)
            .step(compliance * MICRO),
        row("R9", "l_ers", "mm")
            .printed(65.98, 2)
            .note("nicht nachrechenbar")
            .chain(r.bolt_bending * BOLT_MODULUS * inertia(core), 2e-2)
            .step(substitute),
    ]
}

fn plate_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let solid = &r.solid;
    let cone_height = (solid.outer - solid.bearing) / (2.0 * solid.tangent);
    let cone = eq::cone_resilience(BEARING, 7.09, HOLE, 0.444, MODULUS);
    let sleeve = eq::sleeve_resilience(30.82, OUTER, HOLE, MODULUS);
    vec![
        row("R3", "tan φ_D", "–")
            .printed(0.444, 3)
            .chain(r.cone_tangent, 2e-3)
            .step(eq::cone_tangent_through(
                CLAMP_LENGTH / BEARING,
                OUTER / BEARING,
            )),
        row("R3", "D_A,Gr", "mm")
            .printed(32.3, 1)
            .chain(r.limit_diameter, 2e-3)
            .step(eq::limit_diameter(BEARING, 1.0, CLAMP_LENGTH, 0.444)),
        row("R3", "l_V", "mm")
            .printed(7.09, 2)
            .chain(cone_height, 2e-3)
            .step((OUTER - BEARING) / (2.0 * 0.444)),
        row("R3", "l_H", "mm")
            .printed(30.82, 2)
            .chain(r.clamp_length - 2.0 * cone_height, 2e-3)
            .step(CLAMP_LENGTH - 2.0 * 7.09),
        row("R3", "δ_P", "10⁻⁶ mm/N")
            .printed(1.351, 3)
            .chain(r.parts * MICRO, 3e-3)
            .step((2.0 * cone + sleeve) * MICRO),
    ]
}

fn bending_rows(found: &Verification) -> Vec<Row> {
    let r = &found.resilience;
    let e = found.eccentric.expect("eccentric");
    let solid = &r.solid;
    let cone_height = (solid.outer - solid.bearing) / (2.0 * solid.tangent);
    let ends = [solid.bearing, solid.outer];
    let chain_cone = |offset: f64| eqx::cone_inertia(cone_height, solid.tangent, ends, offset);
    let cone = |offset: f64| eqx::cone_inertia(7.09, 0.444, [BEARING, OUTER], offset);
    let bending = CLAMP_LENGTH / (MODULUS * 3157.8);
    let unit = "10⁻⁶ mm/N";
    let series = [[7.09, 2492.4], [7.09, 2492.4], [30.82, 3600.0]];
    vec![
        row("R3", "I_Bers,V", "mm⁴")
            .printed(2424.5, 1)
            .note("Faktor 0,147")
            .chain(chain_cone(0.0), 5e-3)
            .step(cone(0.0)),
        row("R3", "I_Bers,Ve", "mm⁴")
            .printed(2492.4, 1)
            .chain(chain_cone(e.layout.offset), 5e-3)
            .step(2424.5 + cone(OFFSET) - cone(0.0)),
        row("R3", "I_Bers", "mm⁴")
            .printed(3157.8, 1)
            .chain(e.body.inertia, 5e-3)
            .step(eqx::series_inertia(&series)),
        row("R9", "Ī_Bers", "mm⁴")
            .printed(2837.8, 1)
            .note("nicht nachrechenbar")
            .chain(e.body.inertia_net, 5e-3)
            .step(3157.8 - inertia(HOLE)),
        row("R3", "δ*_P", unit)
            .printed(1.368, 3)
            .chain(e.parts_clamping * MICRO, 3e-3)
            .step(eqx::eccentric_resilience(1.351e-6, [OFFSET, OFFSET], bending) * MICRO),
        row("R3", "δ**_P", unit)
            .printed(1.685, 3)
            .chain(e.parts_loading * MICRO, 3e-3)
            .step(eqx::eccentric_resilience(1.351e-6, [LEVER, OFFSET], bending) * MICRO),
        row("R3", "n", "–")
            .printed(0.58, 2)
            .chain(r.introduction.expect("factor n"), 2e-2),
        row("R3", "Φ*_en", "–")
            .printed(0.098, 3)
            .chain(r.factor_bolt, 1e-2)
            .step(0.58 * eq::load_factor(1.685, 0.0, 8.62, 1.368)),
    ]
}

fn preload_rows(found: &Verification) -> Vec<Row> {
    let preload = &found.preload;
    let demand = &preload.demands[preload.governing];
    let term = eq::thread_term(PITCH, PITCH_DIAMETER, FRICTION_MIN);
    let table = eq::permitted_preload(WAIST_AREA, WAIST, 0.9, PROOF, PITCH_DIAMETER, term);
    vec![
        row("R3", "F_SA", "N")
            .printed(490.0, 0)
            .chain(found.checks.additional_load, 1e-2)
            .step(0.098 * AXIAL),
        row("R3", "F_PA", "N")
            .printed(4510.0, 0)
            .chain(demand.relieved, 2e-3)
            .step((1.0 - 0.098) * AXIAL),
        row("R4", "F_Z", "N")
            .printed(1103.0, 0)
            .chain(preload.embedding_loss, 2e-3)
            .step(eq::embedding_loss(0.011, 8.62e-6, 1.351e-6)),
        row("R5", "F_Mmin", "N")
            .printed(21_880.0, 0)
            .chain(preload.required_min, 1e-3)
            .step(eq::min_assembly_preload(16_267.0, 4510.0, 1103.0, 0.0)),
        row("R6", "F_Mmax", "N")
            .printed(21_880.0, 0)
            .chain(preload.required_max, 1e-3)
            .step(1.0 * 21_880.0),
        row("R7", "F_MTab", "N")
            .printed(23_800.0, 0)
            .note("Tab. A2")
            .chain(preload.tabulated, 5e-3)
            .step(table),
        row("R7", "F_Mzul", "N")
            .printed(26_444.0, 0)
            .chain(preload.permitted, 5e-3)
            .step(23_800.0 / 0.9),
    ]
}

fn yield_rows(found: &Verification) -> Vec<Row> {
    let y = found.checks.yielding.expect("beyond the yield point");
    let demand = &found.preload.demands[found.preload.governing];
    let term = |friction: f64| eq::thread_term(PITCH, PITCH_DIAMETER, friction);
    let after = |moment: f64| {
        let forces = [490.0, 1103.0, 0.0];
        eq::preload_after_yield(WAIST_AREA, PROOF * HARDENING, moment / 51.6, 0.5, forces)
    };
    let rough = eq::permitted_preload(
        WAIST_AREA,
        WAIST,
        0.9,
        PROOF,
        PITCH_DIAMETER,
        term(FRICTION_MAX),
    );
    vec![
        row("R8", "W_Ppl", "mm³")
            .printed(51.6, 1)
            .chain(y.plastic_modulus, 2e-3)
            .step(eq::plastic_polar_modulus(WAIST, 0.0)),
        row("R8", "M_G", "N·mm")
            .printed(14_043.0, 0)
            .chain(y.smooth.moment, 5e-3)
            .step(eq::thread_moment(
                26_444.0,
                PITCH_DIAMETER,
                term(FRICTION_MIN),
            )),
        row("R8", "F_V1", "N")
            .printed(31_467.0, 0)
            .chain(y.smooth.preload, 5e-3)
            .step(after(14_043.0)),
        row("R8", "F_MTab(μ_Gmax)", "kN")
            .printed(21.5, 1)
            .note("Tab. A2")
            .chain(0.9 * y.rough.assembly * KILO, 6e-3)
            .step(rough * KILO),
        row("R8", "F_M0,2min", "N")
            .printed(23_889.0, 0)
            .chain(y.rough.assembly, 6e-3)
            .step(21_500.0 / 0.9),
        row("R8", "M_G(μ_Gmax)", "N·mm")
            .printed(18_636.0, 0)
            .chain(y.rough.moment, 6e-3)
            .step(eq::thread_moment(
                23_889.0,
                PITCH_DIAMETER,
                term(FRICTION_MAX),
            )),
        row("R8", "F_V1(μ_Gmax)", "N")
            .printed(31_011.0, 0)
            .chain(y.rough.preload, 5e-3)
            .step(after(18_636.0)),
        row("R8", "F_V1min", "N")
            .printed(22_786.0, 0)
            .chain(y.preload_min, 6e-3)
            .step(31_011.0_f64.min(23_889.0 - 1103.0)),
        row("R8", "F_KR1min", "N")
            .printed(18_276.0, 0)
            .chain(demand.clamp_residual, 8e-3)
            .step(22_786.0 - 4510.0),
    ]
}

fn fatigue_rows(found: &Verification) -> Vec<Row> {
    let checks = &found.checks;
    let e = found.eccentric.expect("eccentric");
    let core = inertia(CORE_DIAMETER);
    let ratio = (CLAMP_LENGTH / (MODULUS * 2837.8)) / (65.98 / (BOLT_MODULUS * core));
    let per_force = eqx::bending_stress_per_force(
        0.098,
        [OFFSET, LEVER],
        ratio,
        [STRESS_DIAMETER, STRESS_AREA],
        core,
    );
    vec![
        row("R9", "σ_SAbo", "N/mm²")
            .printed(53.5, 1)
            .chain(e.stress * AXIAL, 1.5e-2)
            .step(per_force * AXIAL),
        row("R9", "σ_ab", "N/mm²")
            .printed(26.8, 1)
            .chain(checks.amplitude, 1.5e-2)
            .step(53.5 / 2.0),
        row("R9", "σ_ASV", "N/mm²")
            .printed(54.0, 0)
            .chain(checks.fatigue_limit.expect("steel"), 1e-2)
            .step(eq::fatigue_limit_rolled_before(DIAMETER)),
        row("R9", "S_D", "–")
            .printed(2.02, 2)
            .chain(checks.fatigue_safety.expect("alternating stress"), 1.5e-2)
            .step(54.0 / 26.8),
    ]
}

fn surface_rows(found: &Verification) -> Vec<Row> {
    let checks = &found.checks;
    let face = |face: Face| {
        let found = checks.bearings.iter().find(|bearing| bearing.face == face);
        *found.expect("bearing")
    };
    let [head, nut] = [face(Face::HeadOnPart), face(Face::NutOnPart)];
    let pressure = 1.4 * 23_800.0;
    let slip = checks.slip.expect("transverse load").1;
    vec![
        row("R10", "A_pK", "mm²")
            .printed(55.2, 1)
            .chain(head.area, 1e-3)
            .step(circle_area(BEARING) - circle_area(HOLE)),
        row("R10", "A_pMu", "mm²")
            .printed(42.1, 1)
            .chain(nut.area, 1e-3)
            .step(circle_area(NUT_BEARING) - circle_area(HOLE)),
        row("R10", "p_K", "N/mm²")
            .printed(603.0, 0)
            .chain(head.pressure_assembly, 5e-3)
            .step(pressure / 55.2),
        row("R10", "p_Mu", "N/mm²")
            .printed(791.0, 0)
            .chain(nut.pressure_assembly, 5e-3)
            .step(pressure / 42.1),
        row("R10", "S_p Kopf", "–")
            .printed(1.64, 2)
            .chain(head.safety, 5e-3)
            .step(LIMIT_PRESSURE / 603.0),
        row("R10", "S_p Mutter", "–")
            .printed(1.25, 2)
            .chain(nut.safety, 5e-3)
            .step(LIMIT_PRESSURE / 791.0),
        row("R12", "S_G", "–")
            .printed(1.12, 2)
            .chain(slip, 1.2e-2)
            .step(18_276.0 / 16_267.0),
    ]
}

fn rows() -> Vec<Row> {
    let found = verify(&cap()).expect("verification");
    let mut rows = load_rows(&found);
    rows.extend(bolt_rows(&found));
    rows.extend(plate_rows(&found));
    rows.extend(bending_rows(&found));
    rows.extend(preload_rows(&found));
    rows.extend(yield_rows(&found));
    rows.extend(fatigue_rows(&found));
    rows.extend(surface_rows(&found));
    rows
}

#[test]
fn b4_agrees_with_every_printed_value() {
    check(&rows());
}

#[test]
fn b4_page_shows_the_comparison() {
    agree("b4.md", &rows());
}
