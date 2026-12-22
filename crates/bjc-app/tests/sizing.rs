// BoltJointCheck - crates/bjc-app/tests/sizing.rs
// Bolt sizes and strength classes compared for one joint.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Instant;

use bjc_app::samples::{self, Sample};
use bjc_app::sizing::{self, State, Variant};
use bjc_core::model::Joint;
use bjc_core::sizing::{family, has_bolts};

fn joint(sample: &Sample) -> Joint {
    sample.project().expect("sample").joint
}

fn grid(joint: &Joint) -> Vec<Vec<Variant>> {
    let class = joint.fasteners[0].strength;
    sizing::grid(joint, &sizing::sizes(joint, false), &family(class))
}

#[test]
fn the_present_bolt_is_judged_like_the_joint_itself() {
    for sample in samples::ALL {
        let joint = joint(sample);
        let Some(present) = sizing::present(&joint) else {
            continue;
        };
        let grid = grid(&joint);
        let mut all = grid.iter().flatten();
        let own = all.find(|found| has_bolts(&joint, found.diameter, found.class));
        let Some(own) = own else {
            continue;
        };
        assert_eq!(own.state, present.state, "{}", sample.key);
        assert_eq!(own.checks.len(), present.checks.len(), "{}", sample.key);
    }
}

#[test]
fn a_stronger_class_never_needs_a_larger_bolt_for_the_pattern() {
    let grid = grid(&joint(&samples::PATTERN));
    let classes = grid[0].len();
    let place = |class| sizing::smallest(&grid, class).map(|found| found.0);
    let sizes: Vec<_> = (0..classes).filter_map(place).collect();
    assert!(!sizes.is_empty());
    assert!(sizes.windows(2).all(|pair| pair[0] >= pair[1]), "{sizes:?}");
}

#[test]
fn a_failing_variant_has_a_check_below_its_requirement() {
    let grid = grid(&joint(&samples::PATTERN));
    let mut failed = grid.iter().flatten();
    let found = failed.find(|found| found.state == State::Failed);
    let tightest = found.expect("failed").tightest().expect("reserve");
    assert!(tightest.reserve.is_some_and(|share| share < 0.0));
}

#[test]
fn a_type_named_after_its_size_follows_it() {
    let joint = joint(&samples::PATTERN);
    let class = joint.fasteners[0].strength;
    let grid = sizing::grid(&joint, &[16.0], &[class]);
    let chosen = grid[0][0].joint.as_ref().expect("joint");
    let taken = sizing::taken(&joint, chosen);
    assert_eq!(taken.fasteners[0].name, "M16");
}

#[test]
fn all_sizes_are_compared_without_a_noticeable_wait() {
    let joint = joint(&samples::PATTERN);
    let start = Instant::now();
    let sizes = sizing::sizes(&joint, true);
    let grid = sizing::grid(&joint, &sizes, &family(joint.fasteners[0].strength));
    for row in &grid {
        let cells = row
            .iter()
            .map(|v| (v.state, v.tightest().map(|c| (c.step.clone(), c.reserve))));
        println!("{} {:?}", row[0].name(), cells.collect::<Vec<_>>());
    }
    println!("{:?} {:?}", start.elapsed(), sizing::window(&grid, &joint));
    // The unoptimized build of the tests is many times slower.
    assert!(start.elapsed().as_secs_f64() < 5.0);
}
