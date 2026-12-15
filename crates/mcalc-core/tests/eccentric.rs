// MCalc - crates/mcalc-core/tests/eccentric.rs
// Eccentric clamping and loading against hand values of VDI 2230 Blatt 1.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::f64::consts::PI;

use mcalc_core::adjoining::Adjoining;
use mcalc_core::calc::single::eccentric_layout::{found, layout};
use mcalc_core::calc::single::verify;
use mcalc_core::eccentric::Eccentric;
use mcalc_core::model::{Joint, Layout, ShapeKind};
use mcalc_core::validate::{validate, IssueKind};

fn near(actual: f64, expected: f64) {
    let scale = expected.abs().max(1e-30);
    assert!(
        (actual - expected).abs() <= 1e-9 * scale,
        "expected {expected}, got {actual}"
    );
}

fn given(load: f64, edges: [f64; 2], breadth: f64) -> Eccentric {
    Eccentric {
        load_distance: Some(load),
        edge_load: Some(edges[0]),
        edge_far: Some(edges[1]),
        breadth: Some(breadth),
        ..Eccentric::default()
    }
}

fn with(eccentric: Eccentric) -> Joint {
    let mut joint = Joint::example();
    joint.fasteners[0].eccentric = Some(eccentric);
    joint
}

/// A centred bolt under a load in its axis gives the concentric results.
#[test]
fn centred_values_give_the_concentric_verification() {
    let plain = verify(&Joint::example()).unwrap();
    let centred = verify(&with(given(0.0, [20.0, 20.0], 40.0))).unwrap();
    let found = centred.eccentric.unwrap();
    near(found.layout.offset, 0.0);
    near(found.layout.lever, 0.0);
    near(found.parts_clamping, plain.resilience.parts);
    near(found.parts_loading, plain.resilience.parts);
    near(centred.resilience.factor_bolt, plain.resilience.factor_bolt);
    near(centred.preload.required_min, plain.preload.required_min);
    near(centred.checks.bolt_load, plain.checks.bolt_load);
    near(centred.checks.amplitude, plain.checks.amplitude);
    assert!(centred
        .preload
        .demands
        .iter()
        .all(|demand| demand.clamp_opening == 0.0));
}

/// Eq. (66), Table 4: the middle of the interface is the axis 0-0; a
/// load beyond the bolt on the same side gives case I, a load between the
/// bolt and 0-0 case II with U on the far side.
#[test]
fn distances_follow_table_4() {
    let joint = with(Eccentric::default());
    let case_one = layout(&joint, 0, &given(9.1, [8.0, 12.0], 25.0)).unwrap();
    near(case_one.offset, 2.0);
    near(case_one.lever, 11.1);
    near(case_one.edge, 10.0);
    near(case_one.width, 20.0);
    near(case_one.inertia, 25.0 * 20.0_f64.powi(3) / 12.0);
    let hole = PI / 4.0 * 13.5 * 13.5;
    near(case_one.area, 25.0 * 20.0 - hole);
    let case_two = layout(&joint, 0, &given(1.0, [12.0, 8.0], 25.0)).unwrap();
    near(case_two.offset, 2.0);
    near(case_two.lever, 1.0);
    near(case_two.edge, -10.0);
}

/// Eq. (59) to (62) for one material: two cones from d_W to D_A and a
/// sleeve between them, I_Bers = l_K / (2 l_V / I_Ve + l_H / I_H).
#[test]
fn bending_body_of_one_material_follows_eq_62() {
    let mut joint = with(given(10.0, [9.0, 11.0], 30.0));
    joint.fasteners[0].outer_diameter = 30.0;
    let result = verify(&joint).unwrap();
    let found = result.eccentric.unwrap();
    let resilience = result.resilience;
    let [d_w, outer] = [16.6, 30.0];
    let tangent = resilience.cone_tangent;
    let cone_length = (outer - d_w) / (2.0 * tangent);
    let cubes = d_w.powi(3) * outer.powi(3) / (outer.powi(3) - d_w.powi(3));
    let cone = 3.0 * PI / 64.0 * (outer - d_w) * cubes + PI / 4.0 * outer * outer;
    let sleeve = 30.0 * 20.0_f64.powi(3) / 12.0;
    let clamp = resilience.clamp_length;
    let expected = clamp / (2.0 * cone_length / cone + (clamp - 2.0 * cone_length) / sleeve);
    near(found.body.inertia, expected);
    let extra = clamp / (205_000.0 * expected);
    near(found.parts_clamping, resilience.parts + extra);
    near(found.parts_loading, resilience.parts + 11.0 * extra);
}

fn flange() -> Joint {
    let mut joint = Joint::example();
    for (body, bore) in joint.bodies.iter_mut().zip([130.0, 110.0]) {
        body.shape = ShapeKind::Ring;
        body.size_a = 190.0;
        body.size_b = bore;
    }
    joint.bodies[1].adjoining = Some(Adjoining {
        size_a: 130.0,
        size_b: 0.0,
        x: 0.0,
        z: 0.0,
        height: 20.0,
        wall: Some(10.0),
    });
    joint.patterns.truncate(1);
    joint.patterns[0].layout = Layout::Circle {
        count: 15,
        diameter: 160.0,
        angle: 0.0,
    };
    joint.patterns[0].x = 0.0;
    joint.patterns[0].z = 0.0;
    joint
}

/// On a bolt circle the interface runs radially and the load runs in the
/// middle of the wall of the tube.
#[test]
fn a_flange_gives_edges_load_and_breadth() {
    let joint = flange();
    let values = found(&joint, 0, &Eccentric::default());
    near(values.load_distance.unwrap(), 20.0);
    let [towards, far] = values.edges.unwrap();
    near(towards, 15.0);
    near(far, 15.0);
    near(values.breadth.unwrap(), 2.0 * PI * 80.0 / 15.0);
    assert_eq!(values.load_outside, Some(false));
    let [area, inertia] = values.segment.unwrap();
    near(
        area,
        PI / 15.0 * (95.0 * 95.0 - 65.0 * 65.0) - PI / 4.0 * 13.5 * 13.5,
    );
    let sum = 95.0 * 95.0 + 4.0 * 95.0 * 65.0 + 65.0 * 65.0;
    let pitch = 2.0 * PI * 80.0 / 15.0;
    near(
        inertia,
        pitch * 30.0_f64.powi(3) * sum / (36.0 * 80.0 * 160.0),
    );
    let derived = layout(&joint, 0, &Eccentric::default()).unwrap();
    near(derived.area, area);
    near(derived.inertia, inertia);
    let own = layout(&joint, 0, &given(20.0, [15.0, 15.0], pitch)).unwrap();
    near(own.inertia, pitch * 30.0_f64.powi(3) / 12.0);
}

#[test]
fn missing_values_are_reported() {
    let joint = with(Eccentric::default());
    let kinds: Vec<IssueKind> = validate(&joint)
        .into_iter()
        .map(|issue| issue.kind)
        .collect();
    assert!(kinds.contains(&IssueKind::EccentricLoad));
    assert!(kinds.contains(&IssueKind::EccentricEdge));
    assert!(kinds.contains(&IssueKind::EccentricBreadth));
    let mut flange = flange();
    flange.fasteners[0].eccentric = Some(Eccentric::default());
    let kinds: Vec<IssueKind> = validate(&flange)
        .into_iter()
        .map(|issue| issue.kind)
        .collect();
    assert!(!kinds.iter().any(|kind| matches!(
        kind,
        IssueKind::EccentricLoad | IssueKind::EccentricEdge | IssueKind::EccentricBreadth
    )));
}
