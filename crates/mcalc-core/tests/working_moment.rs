// MCalc - crates/mcalc-core/tests/working_moment.rs
// A working moment M_B at an eccentric bolting point, VDI 2230 Blatt 1, 5.3.1.3 and 5.3.2.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::single::yielding::smallest_in_service;
use mcalc_core::calc::single::{verify, Verification};
use mcalc_core::eccentric::Eccentric;
use mcalc_core::model::Joint;

const MOMENT: f64 = 20_000.0;

fn near(actual: f64, expected: f64, scale: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9 * scale,
        "expected {expected}, got {actual}"
    );
}

fn joint(load: f64, edges: [f64; 2], moment: Option<f64>) -> Joint {
    let mut joint = Joint::example();
    joint.fasteners[0].eccentric = Some(Eccentric {
        load_distance: Some(load),
        edge_load: Some(edges[0]),
        edge_far: Some(edges[1]),
        breadth: Some(25.0),
        moment,
        ..Eccentric::default()
    });
    joint
}

fn governing_axial(found: &Verification) -> f64 {
    let loads = found.preload.demands.iter().map(|demand| demand.axial);
    loads.fold(0.0, f64::max)
}

/// On a centred bolt M_B adds no bolt load, Phi*_m = 0 of Eq. (98), but
/// bends the bolt with beta_P / beta_S M_B, Eq. (184), and needs the
/// clamp load M_B u A_D / I_BT against opening, (R2/3).
#[test]
fn a_moment_on_a_centred_bolt_bends_it() {
    let plain = verify(&joint(0.0, [20.0, 20.0], None)).unwrap();
    let bent = verify(&joint(0.0, [20.0, 20.0], Some(MOMENT))).unwrap();
    let found = bent.eccentric.unwrap();
    assert_eq!(found.moment_factor, 0.0);
    assert_eq!(found.moment_load, 0.0);
    near(bent.checks.bolt_load, plain.checks.bolt_load, 1e5);
    let ratio = found.body.resilience_net / bent.resilience.bolt_bending;
    near(found.bending[1], ratio * MOMENT, MOMENT);
    let layout = found.layout;
    let opening = MOMENT * layout.edge * layout.area / layout.inertia;
    for demand in &bent.preload.demands {
        near(demand.clamp_opening, opening, 1e5);
    }
    assert_eq!(plain.checks.bending, 0.0);
    assert!(bent.checks.bending > 0.0);
    assert!(bent.checks.working_stress > plain.checks.working_stress);
}

/// F_Aab of Eq. (104) closes the edge U: with F_K of Eq. (102) and M_Kl
/// of Eq. (103) the interface pressure p(u) of Eq. (99) is zero.
#[test]
fn the_opening_limit_ends_the_pressure_at_the_edge() {
    let found = verify(&joint(9.1, [8.0, 12.0], Some(MOMENT))).unwrap();
    let eccentric = found.eccentric.unwrap();
    let layout = eccentric.layout;
    let fastener = &Joint::example().fasteners[0];
    let preload = smallest_in_service(fastener, &found.preload);
    let axial = eccentric.opening_limit.unwrap();
    let factor = found.resilience.factor_clamp;
    let per = eccentric.moment_relief;
    let offset = layout.offset;
    let clamp = preload - (1.0 - factor) * axial + per * MOMENT;
    let moment =
        axial * (layout.lever - factor * offset) - preload * offset + MOMENT * (1.0 - per * offset);
    let pressure = -clamp / layout.area + moment * layout.edge / layout.inertia;
    near(pressure, 0.0, preload / layout.area);
}

/// M_B adds Phi*_m / s_sym M_B to the bolt load, Eq. (96), and opens the
/// interface earlier; a moment the other way round closes it.
#[test]
fn a_moment_loads_the_bolt_and_moves_the_opening_limit() {
    let plain = verify(&joint(9.1, [8.0, 12.0], None)).unwrap();
    let opening = verify(&joint(9.1, [8.0, 12.0], Some(MOMENT))).unwrap();
    let closing = verify(&joint(9.1, [8.0, 12.0], Some(-MOMENT))).unwrap();
    let found = opening.eccentric.unwrap();
    let offset = found.layout.offset;
    near(
        found.moment_load,
        found.moment_factor / offset * MOMENT,
        1e3,
    );
    let added = opening.checks.additional_load - plain.checks.additional_load;
    near(added, found.moment_load, 1e5);
    let limit = |result: &Verification| result.eccentric.unwrap().opening_limit.unwrap();
    assert!(limit(&opening) < limit(&plain));
    assert!(limit(&closing) > limit(&plain));
    let axial = governing_axial(&plain);
    let stress = found.stress(axial);
    let without = plain.eccentric.unwrap().stress(axial);
    assert!(stress > without);
}
