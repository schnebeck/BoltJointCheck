// MCalc - crates/mcalc-core/tests/outer_diameter.rs
// Tests of the outside diameter D_A of every bolt from the joint geometry.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::calc::single::verify;
use mcalc_core::model::Joint;
use mcalc_core::outer_diameter::derived_outer_diameters;
use mcalc_core::project::Project;

const SAMPLE: &str = include_str!("../../../samples/bolt-pattern.mcalc");

/// Two plates 120 mm (x) by 200 mm (z) around the origin with four bolts
/// M12 at x = -40, 40 and z = -75, 75 in holes of 13.5 mm.
fn plate() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn the_nearest_hole_limits_the_outside_diameter() {
    // Edge distances of S1 at (-40, -75): 100, 20, 175 and 25 mm, twice
    // the mean 160 mm; S4 lies 80 mm away: 2 * 80 - 13.5 = 146.5 mm.
    let found = derived_outer_diameters(&plate());
    assert_eq!(found.len(), 4);
    for value in found {
        close(value.expect("interface"), 146.5);
    }
}

#[test]
fn far_neighbours_leave_twice_the_mean_edge_distance() {
    // With S1 and S2 alone the neighbour lies 150 mm away: 286.5 mm.
    let mut joint = plate();
    joint.patterns.truncate(2);
    let found = derived_outer_diameters(&joint);
    close(found[0].expect("interface"), 160.0);
}

#[test]
fn every_bolt_is_verified_with_its_own_outside_diameter() {
    let mut derived = plate();
    derived.fasteners[0].outer_derived = true;
    let with_derived = verify(&derived).unwrap();
    assert_eq!(with_derived.outer.len(), 4);
    close(with_derived.outer[0].diameter, 146.5);
    let mut given = plate();
    given.fasteners[0].outer_diameter = 146.5;
    let with_given = verify(&given).unwrap();
    assert!(with_given.outer.is_empty());
    close(with_derived.resilience.parts, with_given.resilience.parts);
    close(
        with_derived.preload.required_min,
        with_given.preload.required_min,
    );
}

#[test]
fn bolts_with_different_outside_diameters_differ_in_their_demands() {
    let mut joint = plate();
    joint.patterns.truncate(3);
    joint.fasteners[0].outer_derived = true;
    let found = verify(&joint).unwrap();
    // S2 at (-40, 75) has S1 150 mm and S3 80 mm away, S1 only S2 at
    // 150 mm: twice its mean edge distance, 160 mm.
    close(found.outer[0].diameter, 160.0);
    close(found.outer[1].diameter, 146.5);
    assert_eq!(found.preload.demands.len(), 3);
}

#[test]
fn a_close_neighbour_makes_the_parts_softer() {
    // S3 moved to (-28, -59), 20 mm from S1: 2 * 20 - 13.5 = 26.5 mm.
    let mut joint = plate();
    joint.patterns.truncate(3);
    joint.patterns[2].x = -28.0;
    joint.patterns[2].z = -59.0;
    let given = verify(&joint).unwrap();
    joint.fasteners[0].outer_derived = true;
    let found = verify(&joint).unwrap();
    close(found.outer[0].diameter, 26.5);
    assert!(found.outer[0].diameter < found.resilience.limit_diameter);
    assert!(found.outer[0].parts > given.resilience.parts);
}
