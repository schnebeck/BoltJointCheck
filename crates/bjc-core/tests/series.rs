// BoltJointCheck - crates/bjc-core/tests/series.rs
// One changed value and what follows it.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::JointKind;
use bjc_core::calc::single::resilience::clamp_length;
use bjc_core::calc::CalcKind;
use bjc_core::model::{Joint, Layout};
use bjc_core::series::range::{Range, RangeError, MOST};
use bjc_core::series::{Follow, Kind, Quantity};

fn thickness(index: usize) -> Quantity {
    let kind = Kind::Thickness;
    Quantity { kind, index }
}

fn line(spacing: f64) -> Joint {
    let mut joint = Joint::example();
    joint.patterns.truncate(1);
    joint.patterns[0].x = -30.0;
    joint.patterns[0].z = 0.0;
    joint.patterns[0].layout = Layout::Line {
        count: 3,
        spacing,
        angle: 0.0,
    };
    joint
}

#[test]
fn the_present_value_leaves_the_joint_alone() {
    for joint in [Joint::example(), line(30.0)] {
        for kind in Kind::ALL {
            for index in kind.places(&joint) {
                let quantity = Quantity { kind, index };
                let value = quantity.value(&joint).expect("value");
                let same = quantity.applied(&joint, value, Follow::ALL);
                assert_eq!(same.as_ref(), Some(&joint), "{kind:?}");
            }
        }
    }
}

#[test]
fn a_variant_equals_the_joint_entered_by_hand() {
    let joint = Joint::example();
    let top = joint.bodies.len() - 1;
    let more = 7.0;
    let value = joint.bodies[top].thickness + more;
    let face: f64 = joint.bodies[1..].iter().map(|body| body.thickness).sum();
    let mut by_hand = joint.clone();
    by_hand.bodies[top].thickness = value;
    for load in &mut by_hand.loads {
        if load.point[1] >= face {
            load.point[1] += more;
        }
    }
    // The bolt of 60 mm takes the next standard length above 67 mm.
    assert_eq!(joint.fasteners[0].bolt_length, 60.0);
    by_hand.fasteners[0].bolt_length = 70.0;
    if by_hand.fasteners[0].shank_length > 0.0 {
        by_hand.fasteners[0].shank_length += 10.0;
    }
    let found = thickness(top).applied(&joint, value, Follow::ALL);
    let found = found.expect("variant");
    assert_eq!(found, by_hand);
    let run = |joint: &Joint| CalcKind::SingleBolt.run(joint).expect("result");
    assert_eq!(run(&found), run(&by_hand));
    assert_ne!(run(&found), run(&joint));
}

#[test]
fn nothing_follows_unless_it_is_asked_for() {
    let joint = Joint::example();
    let mut by_hand = joint.clone();
    by_hand.bodies[1].thickness = 33.0;
    let found = thickness(1).applied(&joint, 33.0, Follow::NONE);
    assert_eq!(found, Some(by_hand));
}

#[test]
fn loads_move_with_the_outer_face_only() {
    let mut joint = Joint::example();
    let load = joint.loads[0].clone();
    joint.loads = vec![load; 3];
    let top: f64 = joint.bodies[1..].iter().map(|body| body.thickness).sum();
    let bottom = -joint.bodies[0].thickness;
    for (load, height) in joint.loads.iter_mut().zip([top + 50.0, top / 2.0, bottom]) {
        load.point[1] = height;
    }
    let heights = |joint: &Joint| -> Vec<f64> {
        let points = joint.loads.iter().map(|load| load.point[1]);
        points.collect()
    };
    let last = joint.bodies.len() - 1;
    let value = joint.bodies[last].thickness + 5.0;
    let upper = thickness(last).applied(&joint, value, Follow::ALL);
    let upper = heights(&upper.expect("variant"));
    assert_eq!(upper, [top + 55.0, top / 2.0, bottom]);
    let value = joint.bodies[0].thickness + 5.0;
    let lower = thickness(0).applied(&joint, value, Follow::ALL);
    let lower = heights(&lower.expect("variant"));
    assert_eq!(lower, [top + 50.0, top / 2.0, bottom - 5.0]);
}

#[test]
fn a_tapped_bolt_keeps_its_engagement_and_stays_in_the_body() {
    let mut joint = Joint::example();
    joint.assembly.joint_kind = JointKind::Tapped;
    joint.bodies[0].thickness = 60.0;
    let engaged = |joint: &Joint| {
        let bolt = &joint.fasteners[0];
        bolt.length_below_bearing() - clamp_length(joint, bolt)
    };
    let before = engaged(&joint);
    let value = joint.bodies[1].thickness + 8.0;
    let thick = thickness(1).applied(&joint, value, Follow::ALL);
    let after = engaged(&thick.expect("variant"));
    assert!(after >= before && after < before + 10.0);
    let shallow = thickness(0).applied(&joint, before / 2.0, Follow::ALL);
    let shallow = engaged(&shallow.expect("variant"));
    assert!(shallow > 0.0 && shallow <= before / 2.0 + 1e-6);
}

#[test]
fn a_special_bolt_keeps_its_length() {
    let mut joint = Joint::example();
    joint.fasteners[0].fitted = true;
    let length = joint.fasteners[0].bolt_length;
    let value = joint.bodies[1].thickness + 8.0;
    let found = thickness(1).applied(&joint, value, Follow::ALL);
    assert_eq!(found.expect("variant").fasteners[0].bolt_length, length);
}

#[test]
fn a_line_of_bolts_keeps_its_middle() {
    let joint = line(30.0);
    let places = |joint: &Joint| -> Vec<f64> {
        let bolts = joint.bolts();
        bolts.iter().map(|bolt| bolt.x).collect()
    };
    let change = |kind, value, follow| {
        let quantity = Quantity { kind, index: 0 };
        places(&quantity.applied(&joint, value, follow).expect("variant"))
    };
    let wide = change(Kind::Spacing, 40.0, Follow::ALL);
    assert_eq!(wide, [-40.0, 0.0, 40.0]);
    let more = change(Kind::Count, 5.0, Follow::ALL);
    assert_eq!(more, [-60.0, -30.0, 0.0, 30.0, 60.0]);
    let fixed = change(Kind::Spacing, 40.0, Follow::NONE);
    assert_eq!(fixed, [-30.0, 10.0, 50.0]);
}

#[test]
fn loads_count_in_percent() {
    let mut joint = Joint::example();
    joint.loads.push(joint.loads[0].clone());
    let force = joint.loads[0].force;
    let half = |kind, index| {
        let quantity = Quantity { kind, index };
        let found = quantity.applied(&joint, 50.0, Follow::ALL);
        let loads = found.expect("variant").loads;
        [loads[0].force, loads[1].force]
    };
    let less = force.map(|part| part / 2.0);
    assert_eq!(half(Kind::AllLoads, 0), [less, less]);
    assert_eq!(half(Kind::OneLoad, 1), [force, less]);
}

#[test]
fn steps_meet_the_ends_without_trailing_digits() {
    let range = |from, to, step| Range { from, to, step };
    let values = range(0.1, 0.3, 0.1).values(Kind::FrictionThread);
    assert_eq!(values, Ok(vec![0.1, 0.2, 0.3]));
    let values = range(10.0, 15.0, 2.0).values(Kind::Thickness);
    assert_eq!(values, Ok(vec![10.0, 12.0, 14.0]));
    let values = range(2.0, 4.0, 0.5).values(Kind::Count);
    assert_eq!(values, Ok(vec![2.0, 3.0, 4.0]));
    let kind = Kind::Thickness;
    let most = range(1.0, MOST as f64, 1.0).values(kind);
    assert_eq!(most.map(|found| found.len()), Ok(MOST));
    let over = range(1.0, MOST as f64 + 1.0, 1.0).values(kind);
    assert_eq!(over, Err(RangeError::TooMany));
    assert_eq!(range(5.0, 4.0, 1.0).values(kind), Err(RangeError::Reversed));
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let found = range(1.0, 5.0, bad).values(kind);
        assert_eq!(found, Err(RangeError::NotPositive), "{bad}");
    }
}

#[test]
fn the_proposed_range_surrounds_the_present_value() {
    let samples = [
        (Kind::Thickness, 15.0),
        (Kind::BoltCircle, 240.0),
        (Kind::Count, 2.0),
        (Kind::FrictionThread, 0.12),
        (Kind::Utilization, 0.9),
        (Kind::TighteningFactor, 1.6),
        (Kind::AllLoads, 100.0),
    ];
    for (kind, present) in samples {
        let range = Range::around(kind, present);
        let values = range.values(kind).expect("values");
        assert!(
            values.len() >= 5 && values.len() <= 11,
            "{kind:?} {values:?}"
        );
        assert!(values[0] < present, "{kind:?} {values:?}");
        assert!(values[values.len() - 1] > present, "{kind:?} {values:?}");
    }
    let factor = Range::around(Kind::TighteningFactor, 1.6);
    assert!(factor.from >= 1.0);
    assert!(Range::around(Kind::Utilization, 0.9).to <= 1.0);
}
