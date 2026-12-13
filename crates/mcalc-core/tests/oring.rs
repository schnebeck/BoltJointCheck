// MCalc - crates/mcalc-core/tests/oring.rs
// Tests of the O-ring: table lookup, groove of the norm, squeeze and fill,
// ring force, checks and the project file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_core::data::oring::{CORDS, FILL_MAX};
use mcalc_core::groove::{Groove, SealLaw};
use mcalc_core::model::Joint;
use mcalc_core::oring::{
    cord, fill, line_force, modulus, size, sizes, squeeze, Medium, ORing, Pressure, RingForce,
};
use mcalc_core::project::Project;
use mcalc_core::validate::{validate, IssueKind};

fn project() -> Project {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    Project::load(&root.join("flange-groove.mcalc")).expect("sample")
}

fn ring_kinds(joint: &Joint) -> Vec<IssueKind> {
    let of_ring = |kind: &IssueKind| format!("{kind:?}").starts_with("Ring");
    let kinds = validate(joint).into_iter().map(|issue| issue.kind);
    kinds.filter(of_ring).collect()
}

fn near(found: f64, wanted: f64, tolerance: f64) {
    assert!(
        (found - wanted).abs() <= tolerance,
        "{found} against {wanted}"
    );
}

#[test]
fn a_size_code_gives_ring_and_groove_of_the_tables() {
    let found = size(263).expect("SC 263");
    assert_eq!(
        [found.d7, found.d8, found.d1, found.d2],
        [190.80, 185.26, 183.74, 3.53]
    );
    assert_eq!(sizes().count(), 346);
    assert!(size(3).is_none());
    let row = cord(3.53).expect("3.53 mm cord");
    assert_eq!(
        [row.width_liquid, row.width_gas, row.depth],
        [5.3, 4.8, 2.7]
    );
    let mut ring = ORing {
        size: 263,
        ..ORing::new()
    };
    let inside = ring.groove().expect("groove");
    assert_eq!(
        [inside.width, inside.depth, inside.wall],
        [5.3, 2.7, 190.80]
    );
    near(inside.diameter, 185.5, 1e-9);
    ring.pressure = Pressure::Outside;
    ring.medium = Medium::Gas;
    let outside = ring.groove().expect("groove");
    assert_eq!([outside.width, outside.wall], [4.8, 185.26]);
    near(outside.diameter, 190.06, 1e-9);
}

#[test]
fn the_first_digit_of_the_code_names_the_cord() {
    let cords = [1.78, 2.62, 3.53, 5.33, 6.99];
    for found in sizes() {
        assert_eq!(
            found.d2,
            cords[usize::from(found.code / 100)],
            "SC {}",
            found.code
        );
    }
}

#[test]
fn every_groove_of_the_norm_keeps_squeeze_and_fill() {
    for row in CORDS {
        let [d2, liquid, gas, depth, least, most, _] = row;
        let installed = squeeze(d2, depth);
        assert!(
            installed >= least && installed <= most,
            "d_2 {d2}: {installed}"
        );
        assert!(fill(d2, liquid, depth) <= FILL_MAX, "d_2 {d2} liquid");
        assert!(fill(d2, gas, depth) <= FILL_MAX, "d_2 {d2} gas");
    }
    near(squeeze(3.53, 2.7), 0.83 / 3.53, 1e-12);
    near(fill(3.53, 5.3, 2.7), 0.684, 1e-3);
}

#[test]
fn the_ring_force_follows_lindley_with_the_modulus_of_gent() {
    near(modulus(70.0), 5.52, 0.01);
    let e = modulus(70.0);
    let c: f64 = 0.2;
    let expected = e * 3.53 * (1.25 * c * c.sqrt() + 50.0 * c.powi(6));
    near(line_force(e, 3.53, c), expected, 1e-12);
    assert_eq!(line_force(e, 3.53, 0.0), 0.0);
    assert_eq!(line_force(e, 3.53, -0.1), 0.0);
    assert!(line_force(e, 3.53, 0.25) > line_force(e, 3.53, 0.2));
    let groove = project().joint.bodies[0].groove.expect("groove");
    let law = groove.law();
    assert_eq!(
        law,
        SealLaw::Cord {
            modulus: e,
            cord: 3.53
        }
    );
}

#[test]
fn own_groove_sizes_are_checked_against_the_limits() {
    let joint = project().joint;
    assert_eq!(ring_kinds(&joint), Vec::new());
    let mut groove = joint.bodies[0].groove.expect("groove");
    let mut ring = groove.ring.expect("ring");
    ring.own_sizes = true;
    groove.ring = Some(ring);
    let checked = |changed: Groove| {
        let mut joint = joint.clone();
        joint.bodies[0].groove = Some(changed);
        ring_kinds(&joint)
    };
    let deep = Groove {
        depth: 3.1,
        ..groove
    };
    assert_eq!(checked(deep), vec![IssueKind::RingSqueezeLow]);
    let shallow = Groove {
        depth: 2.5,
        ..groove
    };
    assert_eq!(checked(shallow), vec![IssueKind::RingSqueezeHigh]);
    let narrow = Groove {
        width: 3.6,
        diameter: 206.25,
        ..groove
    };
    assert_eq!(checked(narrow), vec![IssueKind::RingFill]);
    let moved = Groove {
        diameter: 194.0,
        ..groove
    };
    assert_eq!(checked(moved), vec![IssueKind::RingWall]);
    let unknown = ORing { size: 999, ..ring };
    let odd = Groove {
        ring: Some(unknown),
        ..groove
    };
    assert_eq!(checked(odd), vec![IssueKind::RingSize]);
    let soft = ORing {
        hardness: 20.0,
        ..ring
    };
    let soft_groove = Groove {
        ring: Some(soft),
        ..groove
    };
    assert_eq!(checked(soft_groove), vec![IssueKind::RingHardness]);
    let constant = ORing {
        force: RingForce::PerLength,
        hardness: 20.0,
        ..ring
    };
    let constant_groove = Groove {
        ring: Some(constant),
        force: 3.0,
        ..groove
    };
    assert_eq!(checked(constant_groove), Vec::new());
    assert_eq!(constant_groove.law(), SealLaw::Constant(3.0));
}

#[test]
fn the_groove_takes_the_sizes_of_the_norm_unless_it_keeps_its_own() {
    let mut groove = project().joint.bodies[0].groove.expect("groove");
    groove.depth = 2.0;
    groove.fit();
    assert_eq!(groove.depth, 2.7);
    let mut ring = groove.ring.expect("ring");
    ring.own_sizes = true;
    groove.ring = Some(ring);
    groove.depth = 2.0;
    groove.fit();
    assert_eq!(groove.depth, 2.0);
}

#[test]
fn the_ring_survives_the_project_file() {
    let project = project();
    let text = project.to_text().expect("text");
    assert!(text.contains("size = 266"), "{text}");
    let again = Project::from_text(&text).expect("read back");
    assert_eq!(again.joint.bodies[0].groove, project.joint.bodies[0].groove);
    assert_eq!(again.to_text().expect("text"), text);
}
