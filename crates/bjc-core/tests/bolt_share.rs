// BoltJointCheck - crates/bjc-core/tests/bolt_share.rs
// Bolt patterns that define a bolt or use the bolt of a pattern above.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::bolt_share::{own, owner, owns, prune, share, sources};
use bjc_core::fastener::Fastener;
use bjc_core::model::{Joint, Pattern};

/// Three single bolts that all use the first type.
fn joint() -> Joint {
    let mut joint = Joint::example();
    joint.fasteners = vec![Fastener::example()];
    joint.patterns = (0..3)
        .map(|index| Pattern::single(&format!("S{}", index + 1), index as f64 * 30.0, 0.0))
        .collect();
    joint
}

#[test]
fn the_first_pattern_of_a_type_owns_it() {
    let joint = joint();
    assert!(owns(&joint, 0));
    assert!(!owns(&joint, 1));
    assert_eq!(owner(&joint, 2), Some(0));
    assert_eq!(sources(&joint, 2), vec![0]);
    assert!(sources(&joint, 0).is_empty());
}

#[test]
fn an_own_bolt_is_a_copy_and_others_can_use_it() {
    let mut joint = joint();
    assert!(own(&mut joint, 1));
    assert_eq!(joint.fasteners.len(), 2);
    assert!(owns(&joint, 1));
    assert_eq!(joint.fasteners[1].diameter, joint.fasteners[0].diameter);
    assert_eq!(sources(&joint, 2), vec![0, 1]);
    assert!(!own(&mut joint, 1));
    assert!(share(&mut joint, 2, 1));
    assert_eq!(owner(&joint, 2), Some(1));
}

#[test]
fn a_type_without_patterns_goes() {
    let mut joint = joint();
    own(&mut joint, 1);
    joint.fasteners[1].diameter = 16.0;
    assert!(share(&mut joint, 1, 0));
    assert_eq!(joint.fasteners.len(), 1);
    assert!(joint.patterns.iter().all(|pattern| pattern.fastener == 0));
    assert!(!share(&mut joint, 1, 2));
}

#[test]
fn pruning_keeps_the_types_in_use_and_their_order() {
    let mut joint = joint();
    joint.fasteners = vec![
        Fastener::example(),
        Fastener {
            diameter: 10.0,
            ..Fastener::example()
        },
        Fastener {
            diameter: 16.0,
            ..Fastener::example()
        },
    ];
    joint.patterns[0].fastener = 2;
    joint.patterns[1].fastener = 2;
    joint.patterns[2].fastener = 1;
    prune(&mut joint);
    let sizes: Vec<f64> = joint.fasteners.iter().map(|kind| kind.diameter).collect();
    assert_eq!(sizes, vec![10.0, 16.0]);
    let named: Vec<usize> = joint
        .patterns
        .iter()
        .map(|pattern| pattern.fastener)
        .collect();
    assert_eq!(named, vec![1, 1, 0]);
}

#[test]
fn standard_sizes_mark_the_type() {
    let fastener = Fastener {
        diameter: 10.0,
        pitch: 1.5,
        ..Fastener::example()
    };
    assert!(!fastener.standard);
    let twin = fastener
        .with_standard_sizes()
        .expect("M10 is in the tables");
    assert!(twin.standard);
    assert!((twin.hole_diameter - 11.0).abs() < 1e-9);
    let odd = Fastener {
        diameter: 11.0,
        ..Fastener::example()
    };
    assert!(odd.with_standard_sizes().is_none());
}
