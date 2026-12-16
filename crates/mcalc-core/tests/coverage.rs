// MCalc - crates/mcalc-core/tests/coverage.rs
// Tests of the coverage of the model calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::assembly::HeadKind;
use mcalc_core::calc::single::verify;
use mcalc_core::coverage::{covered, limits, Limit};
use mcalc_core::model::Joint;
use mcalc_core::project::Project;

fn sample(name: &str) -> Joint {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    Project::load(&root.join(name)).expect("sample").joint
}

#[test]
fn samples_of_the_guideline_are_covered() {
    let names = [
        "bolt-pattern.mcalc",
        "bolt-row.mcalc",
        "vdi-2230-1-b1.mcalc",
        "vdi-2230-1-b2.mcalc",
        "vdi-2230-1-b3.mcalc",
        "vdi-2230-1-b4.mcalc",
        "vdi-2230-1-b5.mcalc",
        "flange-circle.mcalc",
    ];
    for name in names {
        assert_eq!(limits(&sample(name)), Vec::new(), "{name}");
    }
}

#[test]
fn countersunk_head_needs_the_fem_calculation() {
    let joint = sample("countersunk-cover.mcalc");
    let found = limits(&joint);
    let name = joint.fasteners[0].name.clone();
    assert_eq!(found, vec![Limit::Countersunk(name)]);
}

#[test]
fn mixed_diameters_need_the_fem_calculation() {
    let mut joint = Joint::example();
    let copy = joint.copy_fastener(0).expect("copy");
    joint.fasteners[copy].diameter = 16.0;
    joint.patterns[0].fastener = copy;
    assert!(limits(&joint).contains(&Limit::MixedDiameters));
}

#[test]
fn moment_on_one_bolt_needs_the_fem_calculation() {
    let mut joint = sample("vdi-2230-1-b1.mcalc");
    assert!(covered(&joint));
    joint.loads[0].moment = [50_000.0, 0.0, 0.0];
    assert_eq!(limits(&joint), vec![Limit::MomentNotCarried]);
}

#[test]
fn eccentric_width_beyond_the_limit_needs_the_fem_calculation() {
    let mut joint = sample("vdi-2230-1-b4.mcalc");
    let eccentric = joint.fasteners[0].eccentric.as_mut().expect("eccentric");
    eccentric.breadth = Some(400.0);
    eccentric.edge_far = Some(200.0);
    eccentric.edge_load = Some(200.0);
    let found = limits(&joint);
    assert!(
        matches!(found.as_slice(), [Limit::EccentricWidth(_, width, limit)] if width > limit),
        "{found:?}"
    );
}

#[test]
fn a_hexagon_head_returns_the_choice() {
    let mut joint = sample("countersunk-cover.mcalc");
    joint.fasteners[0].head_kind = HeadKind::Hexagon;
    assert!(!limits(&joint)
        .iter()
        .any(|limit| matches!(limit, Limit::Countersunk(_))));
}

/// F_V / (1 - Phi): the axial load at which the residual clamp load of
/// (R12/1) reaches zero, Eq. (87).
fn concentric_limit(joint: &Joint) -> f64 {
    let found = verify(joint).unwrap();
    let alpha = joint.fasteners[0].tightening_factor;
    let smallest = found.preload.permitted / alpha - found.preload.embedding_loss;
    smallest / (1.0 - found.resilience.factor_clamp)
}

#[test]
fn concentric_lift_off_needs_the_fem_calculation() {
    let mut joint = sample("vdi-2230-1-b1.mcalc");
    let limit = concentric_limit(&joint);
    // B1 carries 24.9 kN, well below the opening limit.
    assert!(limit > 24_900.0, "{limit}");
    joint.loads[0].force[1] = 1.1 * limit;
    let found = limits(&joint);
    let name = joint.fasteners[0].name.clone();
    assert!(
        matches!(found.as_slice(), [Limit::LiftOff(n, axial, at)]
            if *n == name && (axial - 1.1 * limit).abs() < 1e-6 * limit
                && (at - limit).abs() < 1e-9 * limit),
        "{found:?}"
    );
    joint.loads[0].force[1] = 0.9 * limit;
    assert!(covered(&joint));
}

#[test]
fn eccentric_lift_off_needs_the_fem_calculation() {
    let mut joint = sample("vdi-2230-1-b4.mcalc");
    let found = verify(&joint).unwrap();
    let limit = found
        .eccentric
        .and_then(|e| e.opening_limit)
        .expect("F_Aab");
    // B4 carries 5 kN below the opening limit of Eq. (104).
    assert!(limit > 5000.0, "{limit}");
    joint.loads[0].force[1] = 1.05 * limit;
    let found = limits(&joint);
    assert!(
        matches!(found.as_slice(), [Limit::LiftOff(_, axial, at)] if axial > at),
        "{found:?}"
    );
}
