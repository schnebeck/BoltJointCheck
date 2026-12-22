// BoltJointCheck - crates/bjc-core/tests/hot_body.rs
// Strengths of the clamped bodies at their operating temperature.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::single::{tables, verify, Verification};
use bjc_core::data::materials;
use bjc_core::fittings::Washer;
use bjc_core::hot_body::HotStrength;
use bjc_core::model::{Body, Joint};
use bjc_core::project::Project;
use bjc_core::table::{Cell, ResultTable};
use bjc_core::validate::{has_errors, validate, IssueKind};

const TAPPED: &str = include_str!("../../../samples/vdi-2230-1-b1.bjc");

/// The through-bolt example with its bodies at `temperature`, moduli that
/// stay as at room temperature and a p_G that carries the gain of preload.
fn heated(temperature: f64) -> Joint {
    let mut joint = Joint::example();
    for body in &mut joint.bodies {
        body.material.limit_pressure = 1000.0;
    }
    heat(joint, temperature)
}

fn heat(mut joint: Joint, temperature: f64) -> Joint {
    for body in &mut joint.bodies {
        body.temperature = temperature;
        body.modulus_hot = Some(body.material.modulus);
    }
    joint
}

/// States the share `share` of every strength at room temperature.
fn state(body: &mut Body, share: f64) {
    let material = &body.material;
    body.hot = HotStrength {
        limit_pressure: Some(share * material.limit_pressure),
        tensile_strength: Some(share * material.tensile_strength),
        shear_strength: Some(share * material.shear_strength),
        proof_stress: Some(share * material.proof_stress),
        up_to: body.temperature,
        source: "test report".to_string(),
    };
}

fn verified(joint: &Joint) -> Verification {
    verify(joint).expect("verification")
}

fn checks(joint: &Joint) -> ResultTable {
    let found = tables(joint).expect("tables").into_iter();
    let mut found = found.filter(|table| table.title == "table.checks");
    found.next().expect("table of the checks")
}

/// The verdict of the row `key`; none without such a row.
fn verdict(joint: &Joint, key: &'static str) -> Option<Cell> {
    let table = checks(joint);
    let mut rows = table.rows.iter();
    let row = rows.find(|row| row[1] == Cell::Label(key))?;
    Some(row[5].clone())
}

fn kinds(joint: &Joint) -> Vec<IssueKind> {
    validate(joint).iter().map(|issue| issue.kind).collect()
}

fn assert_within(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "expected {expected}, got {actual}"
    );
}

const UNPROVEN: Cell = Cell::Label("verdict.unproven");

#[test]
fn room_temperature_ends_at_35_degrees() {
    let warm = heated(35.0);
    assert_eq!(verified(&warm).checks.pressure_unproven(), None);
    assert!(!kinds(&warm).contains(&IssueKind::HotStrengthMissing));
    let hot = heated(36.0);
    assert!(verified(&hot).checks.pressure_unproven().is_some());
    assert!(kinds(&hot).contains(&IssueKind::HotStrengthMissing));
}

#[test]
fn a_hot_body_without_a_value_leaves_the_checks_unproven() {
    let joint = heated(120.0);
    let found = verified(&joint).checks;
    // The least p_G is the largest pressure in service.
    let largest = found.bearings.iter().map(|face| face.pressure_working);
    let largest = largest.fold(0.0, f64::max);
    assert_eq!(found.pressure_unproven(), Some(largest));
    assert_eq!(verdict(&joint, "sym.pressure_needed"), Some(UNPROVEN));
    assert_eq!(verdict(&joint, "sym.hole_needed"), Some(UNPROVEN));
    // Eq. (222): the wall needs R_p0,2 = F_Q / (factor h d_tau).
    let shear = found.shear.expect("shear");
    let thinnest = joint.bodies.iter().map(|body| body.thickness);
    let thinnest = thinnest.fold(f64::INFINITY, f64::min);
    let factor = shear.bearing.expect("wall").factor;
    let needed = shear.load / (factor * thinnest * shear.diameter);
    assert_within(shear.unproven_proof.expect("open wall"), needed, 1e-12);
}

#[test]
fn a_stated_value_decides_the_state_in_service_alone() {
    let room = verified(&heated(20.0)).checks;
    let mut joint = heated(120.0);
    joint.bodies.iter_mut().for_each(|body| state(body, 0.5));
    let found = verified(&joint).checks;
    assert_eq!(found.pressure_unproven(), None);
    assert_eq!(verdict(&joint, "sym.pressure_needed"), None);
    assert_eq!(verdict(&joint, "sym.hole_needed"), None);
    for (face, cold) in found.bearings.iter().zip(&room.bearings) {
        let assembled = cold.limit / face.pressure_assembly;
        let working = 0.5 * cold.limit / face.pressure_working;
        assert_within(face.safety, assembled.min(working), 1e-12);
    }
    let [hot, cold] = [found, room].map(|checks| checks.shear.expect("shear"));
    let [hot, cold] = [hot, cold].map(|shear| shear.bearing.expect("wall").proof_stress);
    assert_within(hot, 0.5 * cold, 1e-12);
    assert!(!kinds(&joint).contains(&IssueKind::HotStrengthMissing));
}

#[test]
fn a_surface_that_fails_with_the_cold_value_fails() {
    let mut joint = heated(120.0);
    for body in &mut joint.bodies {
        body.material.limit_pressure = 50.0;
    }
    let failed = Some(Cell::Label("verdict.failed"));
    assert_eq!(verified(&joint).checks.pressure_unproven(), None);
    assert_eq!(verdict(&joint, "sym.pressure_safety"), failed);
    assert_eq!(verdict(&joint, "sym.pressure_needed"), None);
}

/// The tapped body of example B1 in the heat: with the least shear strength
/// that the calculation names and R_m in the same proportion the length of
/// engagement just suffices.
#[test]
fn the_named_shear_strength_just_carries_the_thread() {
    let sample = Project::from_text(TAPPED).expect("sample").joint;
    let mut joint = heat(sample, 120.0);
    let found = verified(&joint).checks;
    let needed = found.engagement_unproven.expect("open thread");
    assert_eq!(verdict(&joint, "sym.engagement_needed"), Some(UNPROVEN));
    let share = needed / joint.bodies[0].material.shear_strength;
    assert!((0.0..1.0).contains(&share), "{share}");
    let ratio = |share: f64, joint: &mut Joint| {
        state(&mut joint.bodies[0], share);
        let found = verified(joint).checks;
        assert_eq!(found.engagement_unproven, None);
        let engagement = found.engagement.expect("engagement");
        engagement.available / engagement.required.expect("length")
    };
    let just = ratio(share, &mut joint);
    assert!((1.0..1.001).contains(&just), "{just}");
    assert!(ratio(0.98 * share, &mut joint) < 1.0);
}

#[test]
fn values_hold_up_to_their_own_temperature() {
    let mut joint = heated(120.0);
    joint.bodies.iter_mut().for_each(|body| state(body, 0.8));
    for body in &mut joint.bodies {
        body.temperature = 150.0;
    }
    assert!(verified(&joint).checks.pressure_unproven().is_some());
    let found = kinds(&joint);
    assert!(found.contains(&IssueKind::HotStrengthRange));
    assert!(found.contains(&IssueKind::HotStrengthMissing));
}

#[test]
fn the_standard_gives_the_proof_stress_of_stainless_plates() {
    let mut joint = heated(150.0);
    for body in &mut joint.bodies {
        body.material = materials::by_name("1.4301").expect("listed");
    }
    let body = &joint.bodies[0];
    // DIN EN 10269, Table 6: 140 at 150 degC, 190 at room temperature.
    assert_eq!(body.working_proof_stress(), Some(140.0));
    let estimate = body.estimated_limit_pressure().expect("estimate");
    assert_within(estimate, 630.0 * 140.0 / 190.0, 1e-12);
    // The estimate is no proof.
    assert_eq!(body.working_limit_pressure(), None);
    let shear = verified(&joint).checks.shear.expect("shear");
    assert_eq!(shear.unproven_proof, None);
}

#[test]
fn a_hot_washer_needs_a_value_of_its_own() {
    let mut joint = heated(20.0);
    let washer = Washer::for_size(joint.fasteners[0].diameter, 900.0);
    joint.fasteners[0].washer_head = Some(washer);
    joint.fasteners[0].temperature = 100.0;
    assert!(verified(&joint).checks.pressure_unproven().is_some());
    assert!(kinds(&joint).contains(&IssueKind::WasherHotMissing));
    let stated = Washer {
        limit_pressure_hot: Some(800.0),
        ..washer
    };
    joint.fasteners[0].washer_head = Some(stated);
    assert_eq!(verified(&joint).checks.pressure_unproven(), None);
    assert!(!kinds(&joint).contains(&IssueKind::WasherHotMissing));
}

#[test]
fn stated_values_are_checked() {
    let mut joint = heated(120.0);
    joint.bodies.iter_mut().for_each(|body| state(body, 0.8));
    let clean = kinds(&joint);
    let own = [
        IssueKind::HotSourceMissing,
        IssueKind::HotStrengthHigh,
        IssueKind::HotStrengthValue,
        IssueKind::HotStrengthRange,
    ];
    assert!(own.iter().all(|kind| !clean.contains(kind)), "{clean:?}");
    joint.bodies[0].hot.source = " ".to_string();
    assert!(kinds(&joint).contains(&IssueKind::HotSourceMissing));
    joint.bodies[0].hot.limit_pressure = Some(5000.0);
    assert!(kinds(&joint).contains(&IssueKind::HotStrengthHigh));
    joint.bodies[0].hot.limit_pressure = Some(0.0);
    assert!(has_errors(&validate(&joint)));
}

#[test]
fn light_alloys_creep_earlier_than_steel() {
    let mut joint = heated(160.0);
    assert!(!kinds(&joint).contains(&IssueKind::BodyRelaxation));
    joint.bodies[0].material = materials::by_name("AlMgSi 1 F31").expect("listed");
    assert!(kinds(&joint).contains(&IssueKind::BodyRelaxation));
    joint.bodies[0].temperature = 159.0;
    assert!(!kinds(&joint).contains(&IssueKind::BodyRelaxation));
}

#[test]
fn stated_values_survive_the_project_file() {
    let mut project = Project::from_text(TAPPED).expect("sample");
    assert!(!project.to_text().expect("text").contains("up_to"));
    project.joint.bodies[0].temperature = 120.0;
    state(&mut project.joint.bodies[0], 0.8);
    let text = project.to_text().expect("text");
    let again = Project::from_text(&text).expect("project");
    assert_eq!(again.joint, project.joint);
}
