// MCalc - crates/mcalc-app/tests/view_bores.rs
// Tests of the bolt holes and counterbores drawn into the bodies of the 3D view.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_app::samples;
use mcalc_app::ui::scene;
use mcalc_app::ui::scene_bores::HOLE_SIDES;
use mcalc_app::ui::solid::Solid;
use mcalc_core::assembly::Counterbore;
use mcalc_core::model::{Bolt, Joint};

const TOLERANCE: f64 = 1e-6;

/// Wall patches of `solid` on the cylinder of `radius` about the bolt axis
/// between the heights `low` and `high`, with normals to the axis.
fn walls(solid: &Solid, bolt: &Bolt, radius: f64, span: [f64; 2]) -> usize {
    let on_wall = |point: &[f64; 3]| {
        let distance = (point[0] - bolt.x).hypot(point[2] - bolt.z);
        let height = point[1] >= span[0] - TOLERANCE && point[1] <= span[1] + TOLERANCE;
        (distance - radius).abs() < TOLERANCE && height
    };
    let to_axis = |points: &[[f64; 3]], normal: [f64; 3]| {
        let point = points[0];
        normal[0] * (bolt.x - point[0]) + normal[2] * (bolt.z - point[2]) > 0.0
    };
    solid
        .patches
        .iter()
        .filter(|patch| patch.normal[1] == 0.0)
        .filter(|patch| patch.points.iter().all(on_wall))
        .filter(|patch| to_axis(&patch.points, patch.normal))
        .count()
}

/// Lowest and highest point of the solid.
fn span(solid: &Solid) -> [f64; 2] {
    let heights = solid
        .patches
        .iter()
        .flat_map(|patch| patch.points.iter().map(|point| point[1]));
    heights.fold([f64::MAX, f64::MIN], |[low, high], y| {
        [low.min(y), high.max(y)]
    })
}

#[test]
fn every_body_shows_the_clearance_hole_of_every_bolt() {
    let joint = Joint::example();
    let scene = scene::build(&joint).expect("scene");
    let radius = joint.fasteners[0].hole_diameter / 2.0;
    for body in &scene.bodies {
        for bolt in &joint.bolts() {
            assert_eq!(walls(body, bolt, radius, span(body)), HOLE_SIDES);
        }
    }
}

#[test]
fn the_thread_body_of_a_tapped_joint_shows_the_nominal_diameter() {
    let joint = samples::FLANGE.project().expect("sample").joint;
    let scene = scene::build(&joint).expect("scene");
    // The first body is followed by its tube; the cover comes last.
    let thread = &scene.bodies[0];
    let cover = scene.bodies.last().expect("cover");
    let hole = joint.fasteners[0].hole_diameter / 2.0;
    for bolt in &joint.bolts() {
        assert_eq!(
            walls(thread, bolt, bolt.diameter / 2.0, span(thread)),
            HOLE_SIDES
        );
        assert_eq!(walls(cover, bolt, hole, span(cover)), HOLE_SIDES);
    }
}

#[test]
fn a_counterbore_shows_its_wall_and_floor_in_the_last_body() {
    let mut joint = Joint::example();
    let recess = Counterbore {
        depth: 6.0,
        diameter: 20.0,
    };
    joint.fasteners[0].counterbore = Some(recess);
    let scene = scene::build(&joint).expect("scene");
    let top = &scene.bodies[1];
    let [low, high] = span(top);
    let floor = high - recess.depth;
    let hole = joint.fasteners[0].hole_diameter / 2.0;
    for bolt in &joint.bolts() {
        let radius = recess.diameter / 2.0;
        assert_eq!(walls(top, bolt, radius, [floor, high]), HOLE_SIDES);
        assert_eq!(walls(top, bolt, hole, [low, floor]), HOLE_SIDES);
        let lower = &scene.bodies[0];
        assert_eq!(walls(lower, bolt, radius, span(lower)), 0);
    }
    let floors = top.patches.iter().filter(|patch| {
        let level = patch
            .points
            .iter()
            .all(|point| (point[1] - floor).abs() < TOLERANCE);
        level && patch.normal[1] > 0.0 && patch.fill.is_some()
    });
    assert_eq!(floors.count(), HOLE_SIDES * joint.bolts().len());
}

#[test]
fn a_bolt_outside_a_body_leaves_it_whole() {
    let mut joint = Joint::example();
    // A narrow top plate that none of the bolts at x = +-40 mm reaches.
    joint.bodies[1].size_a = 40.0;
    let scene = scene::build(&joint).expect("scene");
    let radius = joint.fasteners[0].hole_diameter / 2.0;
    for bolt in &joint.bolts() {
        assert_eq!(
            walls(&scene.bodies[1], bolt, radius, span(&scene.bodies[1])),
            0
        );
    }
}
