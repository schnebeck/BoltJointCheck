// MCalc - crates/mcalc-core/tests/waisted_bolt.rs
// Sections of the shank and tightening beyond the yield point: calculation and input check.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::single::verify;
use mcalc_core::data::thread::circle_area;
use mcalc_core::model::Joint;
use mcalc_core::shank::ShankSection;
use mcalc_core::validate::{validate, IssueKind};
use mcalc_core::yielding::BeyondYield;

fn waisted() -> Joint {
    let mut joint = Joint::example();
    joint.fasteners[0].shank_sections = vec![ShankSection {
        length: 15.0,
        diameter: 8.0,
    }];
    joint
}

fn kinds(joint: &Joint) -> Vec<IssueKind> {
    validate(joint)
        .into_iter()
        .map(|issue| issue.kind)
        .collect()
}

/// The waist is a piece of its own and the smallest cross-section A_0: it
/// softens the bolt and lowers F_Mzul a little more than the ratio of the
/// areas, since the torsion of the thinner section is larger.
#[test]
fn a_waist_softens_the_bolt_and_carries_the_preload() {
    let plain = verify(&Joint::example()).expect("plain");
    let found = verify(&waisted()).expect("waisted");
    let fastener = &waisted().fasteners[0];
    assert!((fastener.plain_shank_length() - 5.0).abs() < 1e-12);
    let pieces = found.resilience.pieces;
    assert!((pieces.sections[0].area - circle_area(8.0)).abs() < 1e-9);
    assert!((pieces.shank.length - 5.0).abs() < 1e-12);
    assert!(found.resilience.bolt > plain.resilience.bolt);
    let ratio = found.preload.permitted / plain.preload.permitted;
    let areas = circle_area(8.0) / 84.27;
    assert!(ratio < areas && ratio > 0.8 * areas, "{ratio} {areas}");
}

/// Beyond the yield point F_Mzul is F_MTab / nu and R8 has F_V1.
#[test]
fn beyond_the_yield_point_the_preload_is_the_tabulated_one_over_nu() {
    let mut joint = Joint::example();
    joint.fasteners[0].beyond_yield = Some(BeyondYield::for_friction(0.12));
    let found = verify(&joint).expect("beyond yield");
    let preload = &found.preload;
    let utilization = joint.fasteners[0].utilization;
    assert!((preload.permitted - preload.tabulated / utilization).abs() < 1e-6);
    let after = found.checks.yielding.expect("after yield");
    assert!(after.rough.assembly < after.smooth.assembly);
    assert!(after.preload_min <= after.rough.assembly - preload.embedding_loss);
    assert!(verify(&Joint::example())
        .expect("elastic")
        .checks
        .yielding
        .is_none());
}

#[test]
fn sections_and_yield_values_are_checked() {
    let mut joint = waisted();
    assert!(!kinds(&joint).contains(&IssueKind::ShankSectionsLong));
    joint.fasteners[0].shank_sections[0].length = 25.0;
    assert!(kinds(&joint).contains(&IssueKind::ShankSectionsLong));
    joint.fasteners[0].shank_sections[0] = ShankSection {
        length: 5.0,
        diameter: 20.0,
    };
    assert!(kinds(&joint).contains(&IssueKind::ShankSectionWide));
    joint.fasteners[0].shank_sections[0].diameter = 0.0;
    assert!(kinds(&joint).contains(&IssueKind::ShankSectionSize));
    let mut joint = Joint::example();
    joint.fasteners[0].beyond_yield = Some(BeyondYield {
        friction_thread_max: 0.05,
        hardening: 2.0,
    });
    let found = kinds(&joint);
    assert!(found.contains(&IssueKind::YieldFriction));
    assert!(found.contains(&IssueKind::YieldHardening));
}
