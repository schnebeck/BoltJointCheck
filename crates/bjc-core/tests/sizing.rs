// BoltJointCheck - crates/bjc-core/tests/sizing.rs
// Sizes that follow the nominal diameter of the bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::{JointKind, StrengthClass};
use bjc_core::calc::single::resilience::clamp_length;
use bjc_core::fittings::NutClass;
use bjc_core::model::Joint;
use bjc_core::seat::counterbore_for;
use bjc_core::sizing::{family, preferred, resizable, with_bolts};

const CLASS: StrengthClass = StrengthClass::Class88;

fn example() -> Joint {
    let mut joint = Joint::example();
    joint.fasteners[0].set_strength(CLASS);
    joint
}

#[test]
fn a_through_bolt_fills_its_nut_with_full_thread() {
    let joint = example();
    let present = joint.fasteners[0].diameter;
    let others = [8.0, 10.0, 12.0, 16.0, 24.0];
    for diameter in others.into_iter().filter(|d| *d != present) {
        let found = with_bolts(&joint, diameter, CLASS).expect("sizes");
        let bolt = &found.fasteners[0];
        assert!(bolt.standard);
        let least = clamp_length(&found, bolt) + bolt.nut_height() + 2.0 * bolt.pitch;
        assert!(bolt.bolt_length >= least, "M{diameter}");
        assert!(bolt.bolt_length < least + 20.0, "M{diameter}");
        assert!(bolt.shank_length <= clamp_length(&found, bolt));
    }
}

#[test]
fn a_tapped_bolt_keeps_its_engagement_as_far_as_the_body_is_deep() {
    let mut joint = example();
    joint.assembly.joint_kind = JointKind::Tapped;
    let engaged = |joint: &Joint| {
        let bolt = &joint.fasteners[0];
        bolt.length_below_bearing() - clamp_length(joint, bolt)
    };
    joint.bodies[0].thickness = 200.0;
    let before = engaged(&joint) / joint.fasteners[0].diameter;
    let deep = with_bolts(&joint, 20.0, CLASS).expect("sizes");
    assert!(engaged(&deep) / 20.0 >= before - 1e-9);
    joint.bodies[0].thickness = 12.0;
    let shallow = with_bolts(&joint, 20.0, CLASS).expect("sizes");
    assert!(engaged(&shallow) <= 12.0 + 1e-9);
    assert!(engaged(&shallow) > 0.0);
}

#[test]
fn the_present_size_keeps_every_size_of_the_user() {
    let mut joint = example();
    joint.fasteners[0].hole_diameter += 0.7;
    joint.fasteners[0].bolt_length += 3.0;
    let diameter = joint.fasteners[0].diameter;
    assert_eq!(with_bolts(&joint, diameter, CLASS).as_ref(), Some(&joint));
}

#[test]
fn the_nut_carries_the_bolt() {
    let joint = example();
    let diameter = joint.fasteners[0].diameter;
    let found = with_bolts(&joint, diameter, StrengthClass::Class129).expect("sizes");
    assert_eq!(found.fasteners[0].nut.class, NutClass::Class12);
}

#[test]
fn a_counterbore_grows_with_the_head() {
    let mut joint = example();
    let bolt = &mut joint.fasteners[0];
    bolt.counterbore = Some(counterbore_for(bolt.head_diameter));
    let found = with_bolts(&joint, 16.0, CLASS).expect("sizes");
    let bolt = &found.fasteners[0];
    let wanted = counterbore_for(bolt.head_diameter);
    let bore = bolt.counterbore.expect("counterbore");
    assert!((bore.depth - wanted.depth).abs() < 1e-9);
    assert!((bore.diameter - wanted.diameter).abs() < 1e-9);
}

#[test]
fn a_special_bolt_changes_its_class_only() {
    let mut joint = example();
    joint.fasteners[0].fitted = true;
    assert!(!resizable(&joint));
    assert!(with_bolts(&joint, 20.0, CLASS).is_none());
    let diameter = joint.fasteners[0].diameter;
    assert!(with_bolts(&joint, diameter, StrengthClass::Class109).is_some());
}

#[test]
fn another_class_drops_the_stated_hot_values() {
    let mut joint = example();
    let bolt = &mut joint.fasteners[0];
    bolt.proof_stress_hot = Some(500.0);
    bolt.set_strength(CLASS);
    assert_eq!(bolt.proof_stress_hot, Some(500.0));
    bolt.set_strength(StrengthClass::Class109);
    assert_eq!(bolt.proof_stress_hot, None);
}

#[test]
fn classes_stand_beside_those_of_the_same_kind() {
    assert_eq!(family(CLASS).len(), 5);
    let stainless = family(StrengthClass::A4Class70);
    assert_eq!(stainless.len(), 3);
    assert!(stainless.contains(&StrengthClass::A4Class50));
    assert!(preferred(16.0));
    assert!(!preferred(18.0));
}
