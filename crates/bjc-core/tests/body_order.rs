// BoltJointCheck - crates/bjc-core/tests/body_order.rs
// Tests of exchanging and removing bodies of the stack.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fem::{BodyFace, Face};
use bjc_core::geometry::stack_layers;
use bjc_core::model::{Body, Joint};

/// The example joint with a third body of another thickness and material.
fn three_bodies() -> Joint {
    let mut joint = Joint::example();
    let mut cover = joint.bodies[1].clone();
    cover.name = "Cover".to_string();
    cover.thickness = 7.0;
    cover.material.name = "Aluminium".to_string();
    cover.material.modulus = 70_000.0;
    joint.bodies.push(cover);
    joint
}

fn names(joint: &Joint) -> Vec<&str> {
    joint.bodies.iter().map(|body| body.name.as_str()).collect()
}

fn face(body: usize, face: Face) -> Option<BodyFace> {
    Some(BodyFace { body, face })
}

#[test]
fn a_body_takes_its_material_and_sizes_along() {
    let mut joint = three_bodies();
    let before: Vec<Body> = joint.bodies.clone();
    assert!(joint.swap_bodies(1, 2));
    assert_eq!(joint.bodies[1], before[2]);
    assert_eq!(joint.bodies[2], before[1]);
    assert_eq!(joint.bodies[0], before[0]);
    assert_eq!(joint.bodies[1].material.name, "Aluminium");
}

#[test]
fn the_stack_follows_the_order() {
    let mut joint = three_bodies();
    let first = joint.bodies[0].thickness;
    let cover = joint.bodies[2].thickness;
    assert!(joint.swap_bodies(0, 2));
    let layers = stack_layers(&joint);
    // The cover lies below the interface plane, the others above it.
    assert_eq!(layers[0], [-cover, 0.0]);
    assert_eq!(layers[2][1] - layers[2][0], first);
    assert_eq!(names(&joint)[0], "Cover");
}

#[test]
fn named_faces_follow_their_body() {
    let mut joint = three_bodies();
    joint.fem.support = face(1, Face::Outer);
    joint.fem.load = face(2, Face::Top);
    assert!(joint.swap_bodies(1, 2));
    assert_eq!(joint.fem.support, face(2, Face::Outer));
    assert_eq!(joint.fem.load, face(1, Face::Top));
    assert!(joint.swap_bodies(0, 1));
    assert_eq!(joint.fem.support, face(2, Face::Outer));
    assert_eq!(joint.fem.load, face(0, Face::Top));
}

#[test]
fn faces_left_to_the_rule_stay_with_the_ends_of_the_stack() {
    let mut joint = three_bodies();
    assert!(joint.swap_bodies(0, 2));
    assert_eq!(joint.fem.support, None);
    assert_eq!(joint.fem.load, None);
    assert_eq!(joint.fem.support_face().body, 0);
    assert_eq!(joint.fem.load_face(&joint.bodies).body, 2);
}

#[test]
fn exchanging_twice_restores_the_joint() {
    let mut joint = three_bodies();
    joint.fem.support = face(2, Face::Outer);
    let before = joint.clone();
    assert!(joint.swap_bodies(0, 2));
    assert_ne!(joint, before);
    assert!(joint.swap_bodies(0, 2));
    assert_eq!(joint, before);
}

#[test]
fn places_outside_the_stack_change_nothing() {
    let mut joint = three_bodies();
    let before = joint.clone();
    assert!(!joint.swap_bodies(1, 1));
    assert!(!joint.swap_bodies(0, 3));
    assert!(!joint.remove_body(3));
    assert_eq!(joint, before);
}

#[test]
fn removing_a_body_keeps_the_faces_of_the_others() {
    let mut joint = three_bodies();
    joint.fem.support = face(0, Face::Outer);
    joint.fem.load = face(2, Face::Outer);
    assert!(joint.remove_body(1));
    assert_eq!(names(&joint), ["P1", "Cover"]);
    assert_eq!(joint.fem.support, face(0, Face::Outer));
    assert_eq!(joint.fem.load, face(1, Face::Outer));
    // The face of a removed body goes back to the rule.
    assert!(joint.remove_body(1));
    assert_eq!(joint.fem.load, None);
}
