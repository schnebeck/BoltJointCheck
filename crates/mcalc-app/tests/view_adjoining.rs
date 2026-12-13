// MCalc - crates/mcalc-app/tests/view_adjoining.rs
// Tests of the adjoining structures in the 3D view: solids and pins.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_app::samples;
use mcalc_app::ui::input_adjoining::standard;
use mcalc_app::ui::{scene, scene_adjoining, support_marks};
use mcalc_core::fem::{BodyFace, Face};
use mcalc_core::model::Joint;
use mcalc_core::validate::validate;

const TOLERANCE: f64 = 1e-9;

/// The flange sample: a tube of 220 mm outer diameter, 12 mm wall and
/// 30 mm height under the inner flange of 22 mm thickness.
fn flange() -> Joint {
    samples::FLANGE.project().expect("sample").joint
}

fn radius(point: [f64; 3]) -> f64 {
    point[0].hypot(point[2])
}

/// The point 1 mm behind the middle of the patch, against its normal.
fn behind(normal: [f64; 3], points: &[[f64; 3]]) -> [f64; 3] {
    let count = points.len() as f64;
    let middle = [0, 1, 2].map(|axis| points.iter().map(|point| point[axis]).sum::<f64>() / count);
    [0, 1, 2].map(|axis| middle[axis] - normal[axis])
}

#[test]
fn the_tube_follows_its_body_in_the_scene() {
    let joint = flange();
    let scene = scene::build(&joint).expect("scene");
    assert_eq!(scene.bodies.len(), 3);
    let tube = &scene.bodies[1];
    let points = tube.patches.iter().flat_map(|patch| patch.points.iter());
    let heights: Vec<f64> = points.map(|point| point[1]).collect();
    let lowest = heights.iter().copied().fold(f64::MAX, f64::min);
    let highest = heights.iter().copied().fold(f64::MIN, f64::max);
    assert!((lowest + 52.0).abs() < TOLERANCE);
    assert!((highest + 22.0).abs() < TOLERANCE);
}

#[test]
fn a_rectangular_frame_points_out_of_its_material() {
    let mut joint = Joint::example();
    let mut part = standard(&joint.bodies[1]);
    part.height = 30.0;
    // A wall clear of the head bearings of the bolts at 40 mm and 75 mm.
    part.wall = Some(5.0);
    joint.bodies[1].adjoining = Some(part);
    let frame = scene_adjoining::solid(&joint, 1, [0, 0, 0, 255]).expect("frame");
    assert_eq!(frame.patches.len(), 16);
    // The frame of 120 x 200 mm stands 30 mm high on the plate of 15 mm.
    for patch in &frame.patches {
        let [x, y, z] = behind(patch.normal, &patch.points);
        let opening = x.abs() < 55.0 && z.abs() < 95.0;
        let inside = x.abs() < 60.0 && z.abs() < 100.0 && y > 15.0 && y < 45.0;
        assert!(inside && !opening, "{:?}", patch.normal);
    }
    let issues = validate(&joint);
    assert!(issues.is_empty(), "{issues:?}");
}

#[test]
fn pins_point_at_the_faces_of_the_tube() {
    let mut joint = flange();
    let mut hold = |face: Face| {
        joint.fem.support = Some(BodyFace { body: 0, face });
        joint.fem.load = Some(BodyFace {
            body: 1,
            face: Face::Top,
        });
        support_marks::pins(&joint)
    };
    let end = hold(Face::End);
    assert_eq!(end.len(), 8);
    for pin in &end {
        assert!((pin.tip[1] + 52.0).abs() < TOLERANCE);
        assert!((radius(pin.tip) - 104.0).abs() < TOLERANCE);
        assert_eq!(pin.along, [0.0, 1.0, 0.0]);
    }
    for pin in &hold(Face::AdjoiningOuter) {
        assert!((radius(pin.tip) - 110.0).abs() < TOLERANCE);
        assert!(pin.tip[0] * pin.along[0] + pin.tip[2] * pin.along[2] < 0.0);
    }
    for pin in &hold(Face::AdjoiningInner) {
        assert!((radius(pin.tip) - 98.0).abs() < TOLERANCE);
        assert!(pin.tip[0] * pin.along[0] + pin.tip[2] * pin.along[2] > 0.0);
    }
}
