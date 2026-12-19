// BoltJointCheck - crates/bjc-app/tests/view_moments.rs
// Tests of the moments in the 3D view: arc, vector and place of the value.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::ui::load_marks::{parts, Scale};
use bjc_app::ui::moment_marks::anchor_for;
use bjc_core::model::{Joint, Load};
use eframe::egui;

const UNIT: f64 = 100.0;
const TOLERANCE: f64 = 1e-9;

fn load(force: [f64; 3], moment: [f64; 3]) -> Load {
    Load {
        name: "L".to_string(),
        point: [10.0, 20.0, 30.0],
        force,
        moment,
        plate_pressure: false,
    }
}

fn joint_with(loads: Vec<Load>) -> Joint {
    Joint {
        loads,
        ..Joint::example()
    }
}

fn difference(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(vector: [f64; 3]) -> f64 {
    dot(vector, vector).sqrt()
}

#[test]
fn a_moment_arc_turns_right_handed_about_its_axis() {
    let moment = [3000.0, 500.0, -4000.0];
    let item = load([0.0; 3], moment);
    let joint = joint_with(vec![item.clone()]);
    let scale = Scale::of(&joint, UNIT);
    let [bending, torsion] = parts(moment);
    assert_eq!(bending, [3000.0, 0.0, -4000.0]);
    assert_eq!(torsion, [0.0, 500.0, 0.0]);
    for part in [bending, torsion] {
        let axis = part.map(|value| value / length(part));
        let arc = scale.arc(item.point, part).expect("arc");
        let radius = length(difference(arc[0], item.point));
        // The largest moment reaches well out into the model, a smaller one
        // keeps at least half of that.
        let floor = if part == bending { 0.5 } else { 0.25 };
        assert!(radius >= floor * UNIT && radius <= UNIT);
        for pair in arc.windows(2) {
            let from = difference(pair[0], item.point);
            let to = difference(pair[1], item.point);
            // In the plane normal to the axis, at one radius, turning with
            // the moment.
            assert!(dot(to, axis).abs() < TOLERANCE);
            assert!((length(to) - radius).abs() < TOLERANCE);
            assert!(dot(cross(from, to), axis) > 0.0);
        }
    }
    assert!(scale.arc(item.point, [0.0; 3]).is_none());
}

#[test]
fn a_moment_vector_crosses_its_arc_and_points_the_right_hand_way() {
    let moment = [3000.0, 500.0, -4000.0];
    let item = load([0.0; 3], moment);
    let joint = joint_with(vec![item.clone()]);
    let scale = Scale::of(&joint, UNIT);
    for part in parts(moment) {
        let axis = part.map(|value| value / length(part));
        let arc = scale.arc(item.point, part).expect("arc");
        let radius = length(difference(arc[0], item.point));
        let [tail, tip] = scale.axis(item.point, part).expect("vector");
        let back = difference(tail, item.point);
        let front = difference(tip, item.point);
        // Along the axis through the centre of the arc: the tail behind it,
        // the tip in front of it in the sense of the moment and beyond the
        // arc, so that the heads stand clear of it.
        assert!((dot(back, axis) + length(back)).abs() < TOLERANCE);
        assert!((dot(front, axis) - length(front)).abs() < TOLERANCE);
        assert!(length(back) >= radius - TOLERANCE);
        assert!(length(front) > radius);
    }
    assert!(scale.axis(item.point, [0.0; 3]).is_none());
}

#[test]
fn a_moment_value_extends_away_from_the_model() {
    use egui::{Align, Vec2};
    let corner = |away: Vec2| anchor_for(away).0;
    // Screen y grows downwards: up and to the right is x > 0, y < 0.
    assert_eq!(corner(Vec2::new(1.0, -1.0)), [Align::LEFT, Align::BOTTOM]);
    assert_eq!(corner(Vec2::new(-1.0, -1.0)), [Align::RIGHT, Align::BOTTOM]);
    assert_eq!(corner(Vec2::new(-1.0, 1.0)), [Align::RIGHT, Align::TOP]);
    assert_eq!(corner(Vec2::new(1.0, 1.0)), [Align::LEFT, Align::TOP]);
}
