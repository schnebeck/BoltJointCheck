// BoltJointCheck - crates/bjc-core/tests/seat.rs
// Tests of the seat of the head chosen per bolt pattern.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::HeadKind;
use bjc_core::model::Joint;
use bjc_core::seat::{seat_pattern, set_seat, Seat};

fn seat_of(joint: &Joint, pattern: usize) -> Seat {
    Seat::of(&joint.fasteners[joint.patterns[pattern].fastener])
}

#[test]
fn a_type_of_one_pattern_changes_in_place() {
    let mut joint = Joint::example();
    joint.patterns.truncate(1);
    assert!(seat_pattern(&mut joint, 0, Seat::Counterbore));
    assert_eq!(joint.fasteners.len(), 1);
    assert_eq!(seat_of(&joint, 0), Seat::Counterbore);
    let head = joint.fasteners[0].head_diameter;
    let bore = joint.fasteners[0].counterbore.expect("counterbore");
    assert!(bore.diameter > head && bore.depth > 0.0);
}

#[test]
fn a_shared_type_is_copied_and_found_again() {
    let mut joint = Joint::example();
    assert!(seat_pattern(&mut joint, 1, Seat::Counterbore));
    assert_eq!(joint.fasteners.len(), 2);
    assert_eq!(seat_of(&joint, 0), Seat::Face);
    assert_eq!(seat_of(&joint, 1), Seat::Counterbore);
    assert_eq!(joint.patterns[1].fastener, 1);
    assert_ne!(joint.fasteners[0].name, joint.fasteners[1].name);
    // Back on the face the pattern finds the first type, which differs
    // only in the counterbore.
    assert!(seat_pattern(&mut joint, 1, Seat::Face));
    assert_eq!(joint.patterns[1].fastener, 0);
    assert!(!seat_pattern(&mut joint, 1, Seat::Face));
}

#[test]
fn a_countersink_brings_the_countersunk_head_and_drops_the_washer() {
    let mut fastener = Joint::example().fasteners[0].clone();
    set_seat(&mut fastener, Seat::Counterbore);
    set_seat(&mut fastener, Seat::Countersink);
    assert_eq!(fastener.head_kind, HeadKind::Countersunk);
    assert!(fastener.countersunk.is_some());
    assert!(fastener.counterbore.is_none());
    assert!(fastener.washer_head.is_none());
    set_seat(&mut fastener, Seat::Counterbore);
    assert_eq!(fastener.head_kind, HeadKind::Socket);
    assert!(fastener.countersunk.is_none());
    assert_eq!(Seat::of(&fastener), Seat::Counterbore);
}
