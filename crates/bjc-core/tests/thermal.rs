// BoltJointCheck - crates/bjc-core/tests/thermal.rs
// Tests of the thermal preload change of bolt and clamped parts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::StrengthClass;
use bjc_core::calc::single::thermal::Thermal;
use bjc_core::calc::single::{verify, Verification};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_core::validate::{validate, IssueKind, Severity};

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b1.bjc");

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

/// Example B1 of VDI 2230 Blatt 1: tapped thread joint, one clamped body
/// of 42 mm of 16 MnCr 5 with alpha_T = 11.5e-6 / K.
fn joint() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

/// Delta F'_Vth of Eq. (118) for 100 K difference over l_K = 42 mm with
/// the resiliences at the operating temperature.
fn hundred_kelvin(found: &Verification) -> f64 {
    let resilience = &found.resilience;
    11.5e-6 * 100.0 * 42.0 / (resilience.bolt_hot + resilience.parts_hot)
}

/// The joint with the bolt and every body at `temperature` and moduli that
/// stay as at room temperature.
fn heated_with_room_moduli(temperature: f64) -> Joint {
    let mut joint = joint();
    let fastener = &mut joint.fasteners[0];
    fastener.temperature = temperature;
    fastener.modulus_hot = Some(fastener.modulus_bolt);
    for body in &mut joint.bodies {
        body.temperature = temperature;
        body.modulus_hot = Some(body.material.modulus);
    }
    joint
}

#[test]
fn room_temperature_changes_nothing() {
    let found = verify(&joint()).unwrap();
    assert_eq!(found.preload.thermal, Thermal::default());
}

#[test]
fn equal_heating_of_equal_materials_changes_nothing() {
    let found = verify(&heated_with_room_moduli(120.0)).unwrap();
    let thermal = found.preload.thermal;
    assert!(thermal.change.abs() < 1e-9, "{thermal:?}");
    assert!(thermal.modulus_loss.abs() < 1e-12, "{thermal:?}");
}

/// Eq. (117): lower moduli at the same lengthening lose a share of the
/// preload. F_KRmin drops by it, (R12/1) at F_Mzul / alpha_A - F_Z, and
/// F_Mmin rises by it, (R5/1) at the preload that leaves the clamp load.
#[test]
fn lower_moduli_lose_a_share_of_the_preload() {
    let room = verify(&heated_with_room_moduli(120.0)).unwrap();
    let mut joint = heated_with_room_moduli(120.0);
    joint.fasteners[0].modulus_hot = None;
    let hot = verify(&joint).unwrap();
    let r = &hot.resilience;
    let fastener = &joint.fasteners[0];
    let ratio = fastener.modulus_bolt / fastener.hot_modulus();
    assert_within(r.bolt_hot, r.bolt * ratio, 1e-12);
    let share = 1.0 - (r.bolt + r.parts) / (r.bolt_hot + r.parts_hot);
    assert!(share > 0.0);
    assert_within(hot.preload.thermal.modulus_loss, share, 1e-12);
    let preload = &hot.preload;
    let at_room = preload.permitted / fastener.tightening_factor - preload.embedding_loss;
    let loss = preload.thermal.at(at_room);
    let lowered = room.preload.demands[0].clamp_residual - preload.demands[0].clamp_residual;
    assert_within(lowered, loss, 1e-9);
    let demand = &preload.demands[0];
    let kept = demand.clamp_required + demand.relieved;
    let raised = preload.required_min - room.preload.required_min;
    assert_within(raised, kept * share / (1.0 - share), 1e-9);
    // R7 and the residual clamp load of R12 meet at the same point.
    let room_left = preload.permitted / fastener.tightening_factor - preload.required_min;
    let clamp_left = demand.clamp_residual - demand.clamp_required;
    assert_within(clamp_left, room_left * (1.0 - share), 1e-9);
}

#[test]
fn a_hotter_bolt_loses_preload_and_needs_more() {
    let room = verify(&joint()).unwrap();
    let mut joint = joint();
    joint.fasteners[0].temperature = 120.0;
    let hot = verify(&joint).unwrap();
    let loss = hundred_kelvin(&hot);
    assert_within(hot.preload.thermal.change, loss, 1e-9);
    // (R5/1): F_Mmin rises by Delta F_Vth of Eq. (117) at the raised
    // preload; (R12/1): it lowers F_KRmin.
    let raised = hot.preload.required_min - room.preload.required_min;
    let needed = hot.preload.required_min - hot.preload.embedding_loss;
    assert_within(raised, hot.preload.thermal.at(needed), 1e-9);
    let preload = &hot.preload;
    let at_room = preload.permitted / joint.fasteners[0].tightening_factor - preload.embedding_loss;
    let lowered = room.preload.demands[0].clamp_residual - preload.demands[0].clamp_residual;
    assert_within(lowered, preload.thermal.at(at_room), 1e-9);
    // (R8/1): a loss does not lower F_Smax.
    assert_within(hot.checks.bolt_load, room.checks.bolt_load, 1e-12);
}

#[test]
fn hotter_parts_raise_the_bolt_load() {
    let room = verify(&joint()).unwrap();
    let mut joint = joint();
    joint.bodies[1].temperature = 120.0;
    let hot = verify(&joint).unwrap();
    let gain = hundred_kelvin(&hot);
    assert_within(hot.preload.thermal.change, -gain, 1e-9);
    // Bolt at room temperature and a body material outside Table A10.
    assert_eq!(hot.preload.thermal.modulus_loss, 0.0);
    // (R8/1): F_Smax = F_Mzul + F_SA - Delta F_Vth with the gain.
    assert_within(hot.checks.bolt_load - room.checks.bolt_load, gain, 1e-9);
    // (R5/1) and (R12/1) count a gain as none.
    assert_within(hot.preload.required_min, room.preload.required_min, 1e-12);
}

#[test]
fn temperatures_beyond_the_bolt_range_are_warned() {
    let thermal = |joint: &Joint| {
        let all = validate(joint).into_iter();
        let warned = |kind: IssueKind| {
            matches!(
                kind,
                IssueKind::BodyTemperature | IssueKind::BoltTemperature
            )
        };
        all.filter(|issue| warned(issue.kind)).collect::<Vec<_>>()
    };
    let mut joint = joint();
    assert!(thermal(&joint).is_empty());
    joint.fasteners[0].temperature = 200.0;
    joint.bodies[1].temperature = -60.0;
    let found = thermal(&joint);
    let kinds: Vec<IssueKind> = found.iter().map(|issue| issue.kind).collect();
    assert_eq!(
        kinds,
        vec![IssueKind::BodyTemperature, IssueKind::BoltTemperature]
    );
    assert_eq!(found[0].values, [-60.0, -50.0]);
    assert_eq!(found[1].values, [200.0, 150.0]);
    assert!(found
        .iter()
        .all(|issue| issue.kind.severity() == Severity::Warning));
}

/// Table A10: linear between 20 degC and the tabulated temperatures, the
/// ferritic row for a steel bolt, X5CrNi18-10 for a stainless one, the
/// row of a body whose material name names a material of the table.
#[test]
fn moduli_at_temperature_follow_table_a10() {
    let mut joint = joint();
    let fastener = &mut joint.fasteners[0];
    fastener.temperature = 110.0;
    let modulus = fastener.modulus_bolt;
    assert_within(fastener.hot_modulus(), modulus * 203.5 / 211.0, 1e-12);
    fastener.temperature = 800.0;
    assert_within(fastener.hot_modulus(), modulus * 127.0 / 211.0, 1e-12);
    fastener.strength = StrengthClass::A2Class70;
    fastener.temperature = 300.0;
    assert_within(fastener.hot_modulus(), modulus * 179.0 / 200.0, 1e-12);
    fastener.modulus_hot = Some(150_000.0);
    assert_eq!(fastener.hot_modulus(), 150_000.0);
    let body = &mut joint.bodies[1];
    body.temperature = 400.0;
    assert_eq!(body.hot_modulus(), body.material.modulus);
    body.material.name = "X21 CrMoNiV 12-1".to_string();
    assert_within(
        body.hot_modulus(),
        body.material.modulus * 179.0 / 216.0,
        1e-12,
    );
    body.material.name = "Stahl 1.4980".to_string();
    assert_within(
        body.hot_modulus(),
        body.material.modulus * 183.0 / 211.0,
        1e-12,
    );
}
