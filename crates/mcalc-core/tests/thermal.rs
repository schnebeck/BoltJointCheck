// MCalc - crates/mcalc-core/tests/thermal.rs
// Tests of the thermal preload change of bolt and clamped parts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{validate, IssueKind, Severity};

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b1.mcalc");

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

/// Delta F_Vth of Eq. (R4/2) for a lengthening difference of 100 K over
/// the clamp length at alpha = 11.5e-6 / K.
fn hundred_kelvin(found: &Verification) -> f64 {
    let resilience = &found.resilience;
    11.5e-6 * 100.0 * 42.0 / (resilience.bolt + resilience.parts)
}

#[test]
fn room_temperature_changes_nothing() {
    let found = verify(&joint()).unwrap();
    assert_eq!(found.preload.thermal, 0.0);
}

#[test]
fn equal_heating_of_equal_materials_changes_nothing() {
    let mut joint = joint();
    joint.fasteners[0].temperature = 120.0;
    for body in &mut joint.bodies {
        body.temperature = 120.0;
    }
    let found = verify(&joint).unwrap();
    assert!(
        found.preload.thermal.abs() < 1e-9,
        "{}",
        found.preload.thermal
    );
}

#[test]
fn a_hotter_bolt_loses_preload_and_needs_more() {
    let room = verify(&joint()).unwrap();
    let mut joint = joint();
    joint.fasteners[0].temperature = 120.0;
    let hot = verify(&joint).unwrap();
    let loss = hundred_kelvin(&hot);
    assert_within(hot.preload.thermal, loss, 1e-9);
    // (R5/1): the loss adds to F_Mmin; (R12/1): it lowers F_KRmin.
    let raised = hot.preload.required_min - room.preload.required_min;
    assert_within(raised, loss, 1e-9);
    let lowered = room.preload.demands[0].clamp_residual - hot.preload.demands[0].clamp_residual;
    assert_within(lowered, loss, 1e-9);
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
    assert_within(hot.preload.thermal, -gain, 1e-9);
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
