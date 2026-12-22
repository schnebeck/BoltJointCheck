// BoltJointCheck - crates/bjc-app/tests/view3d.rs
// Tests of the 3D view: projection of the standard views and solids of the scene.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::samples;
use bjc_app::ui::camera::{Camera, Preset};
use bjc_app::ui::scene;
use bjc_app::ui::scene_bounds::Extent;
use bjc_app::ui::solid::{tube, Pillar};
use bjc_core::model::{Bolt, Joint};
use eframe::egui::{Pos2, Rect, Vec2};

const SURFACE: Rect = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(400.0, 400.0));
const RADIUS: f64 = 100.0;
const EXTENT: Extent = Extent {
    center: [0.0; 3],
    across: RADIUS,
    upright: 30.0,
};
const TOLERANCE: f32 = 1e-3;

fn seen(preset: Preset, point: [f64; 3]) -> Vec2 {
    let projection = Camera::preset(preset).projection(&EXTENT, SURFACE);
    projection.point(point) - SURFACE.center()
}

fn assert_along(vector: Vec2, direction: Vec2) {
    let length = vector.length();
    assert!(length > 1.0, "{vector:?}");
    assert!(
        (vector / length - direction).length() < TOLERANCE,
        "{vector:?}"
    );
}

#[test]
fn top_view_shows_z_to_the_right_and_x_upwards() {
    assert_along(seen(Preset::Top, [0.0, 0.0, 10.0]), Vec2::RIGHT);
    assert_along(seen(Preset::Top, [10.0, 0.0, 0.0]), Vec2::UP);
    assert!(seen(Preset::Top, [0.0, 10.0, 0.0]).length() < TOLERANCE);
}

#[test]
fn side_view_shows_z_to_the_right_and_y_upwards() {
    assert_along(seen(Preset::Side, [0.0, 0.0, 10.0]), Vec2::RIGHT);
    assert_along(seen(Preset::Side, [0.0, 10.0, 0.0]), Vec2::UP);
    assert!(seen(Preset::Side, [10.0, 0.0, 0.0]).length() < TOLERANCE);
}

#[test]
fn front_view_shows_x_to_the_right_and_y_upwards() {
    assert_along(seen(Preset::Front, [10.0, 0.0, 0.0]), Vec2::RIGHT);
    assert_along(seen(Preset::Front, [0.0, 10.0, 0.0]), Vec2::UP);
}

#[test]
fn upper_points_lie_in_front_in_the_top_view() {
    let projection = Camera::preset(Preset::Top).projection(&EXTENT, SURFACE);
    assert!(projection.depth([0.0, 20.0, 0.0]) > projection.depth([0.0, 0.0, 0.0]));
}

#[test]
fn the_fitted_model_fills_a_wide_and_a_high_surface() {
    for size in [Vec2::new(900.0, 300.0), Vec2::new(300.0, 900.0)] {
        let surface = Rect::from_min_size(Pos2::ZERO, size);
        for preset in Preset::ALL {
            let projection = Camera::preset(preset).projection(&EXTENT, surface);
            let mut found = Rect::NOTHING;
            for step in 0..360 {
                let (sin, cos) = f64::from(step).to_radians().sin_cos();
                for y in [-EXTENT.upright, EXTENT.upright] {
                    found.extend_with(projection.point([RADIUS * cos, y, RADIUS * sin]));
                }
            }
            assert!(surface.contains_rect(found), "{preset:?} {found:?}");
            let free = (size - found.size()).min_elem();
            assert!(free < 61.0, "{preset:?} {free}");
        }
    }
}

#[test]
fn zoom_keeps_the_point_under_the_pointer() {
    let mut camera = Camera::default();
    let point = [30.0, 10.0, -20.0];
    let before = camera.projection(&EXTENT, SURFACE).point(point);
    camera.zoom_about(1.7, before - SURFACE.center());
    let after = camera.projection(&EXTENT, SURFACE).point(point);
    assert!((after - before).length() < TOLERANCE);
    assert!((camera.zoom - 1.7).abs() < TOLERANCE);
}

#[test]
fn eye_stays_between_bottom_and_top_view() {
    let mut camera = Camera::default();
    camera.turn(Vec2::new(0.0, 10_000.0));
    assert_eq!(camera.pitch, std::f32::consts::FRAC_PI_2);
    camera.turn(Vec2::new(0.0, -100_000.0));
    assert_eq!(camera.pitch, -std::f32::consts::FRAC_PI_2);
}

fn centroid(points: &[[f64; 3]]) -> [f64; 3] {
    let count = points.len() as f64;
    [0, 1, 2].map(|axis| points.iter().map(|point| point[axis]).sum::<f64>() / count)
}

/// Component of the normal along the way from `from` to the middle of the patch.
fn outwardness(normal: [f64; 3], points: &[[f64; 3]], from: [f64; 3]) -> f64 {
    let middle = centroid(points);
    (0..3)
        .map(|axis| normal[axis] * (middle[axis] - from[axis]))
        .sum()
}

/// Patches of a body whose middle lies this close to a bolt axis belong to
/// the hole of that bolt.
const HOLE_REACH: f64 = 15.0;

#[test]
fn normals_of_bodies_and_bolts_point_out_of_the_material() {
    let joint = Joint::example();
    let bolts = joint.bolts();
    let scene = scene::build(&joint).expect("scene");
    assert_eq!(scene.bodies.len(), 2);
    // At least shank, head and nut of each of the four bolts.
    assert!(scene.bolts.len() >= 12);
    for solid in &scene.bolts {
        for patch in &solid.patches {
            assert!(outwardness(patch.normal, &patch.points, solid.center) > 0.0);
        }
    }
    // The faces of a hole point to its axis, the others away from the body.
    for solid in &scene.bodies {
        for patch in &solid.patches {
            let middle = centroid(&patch.points);
            let near = |bolt: &&Bolt| (middle[0] - bolt.x).hypot(middle[2] - bolt.z) < HOLE_REACH;
            match bolts.iter().find(near) {
                Some(bolt) => {
                    let axis = [bolt.x, middle[1], bolt.z];
                    assert!(outwardness(patch.normal, &patch.points, axis) <= 0.0);
                }
                None => assert!(outwardness(patch.normal, &patch.points, solid.center) > 0.0),
            }
        }
    }
}

#[test]
fn bore_of_a_tube_faces_the_axis() {
    let shape = Pillar {
        x: 5.0,
        z: -3.0,
        radius: 40.0,
        low: 0.0,
        high: 10.0,
        sides: 24,
    };
    let solid = tube(shape, 15.0, [0, 0, 0, 255]);
    let walls = solid.patches.iter().filter(|patch| patch.normal[1] == 0.0);
    let towards_axis =
        walls.filter(|patch| outwardness(patch.normal, &patch.points, solid.center) < 0.0);
    assert_eq!(towards_axis.count(), shape.sides);
}

#[test]
fn empty_joint_has_no_scene() {
    assert!(scene::build(&Joint::default()).is_none());
}

/// Height range of a solid along the bolt axes.
fn heights(solid: &bjc_app::ui::solid::Solid) -> [f64; 2] {
    let ys = solid
        .patches
        .iter()
        .flat_map(|patch| patch.points.iter().map(|point| point[1]));
    ys.fold([f64::MAX, f64::MIN], |[low, high], y| {
        [low.min(y), high.max(y)]
    })
}

/// Smallest overlap along the axis that counts as one part inside another.
const OVERLAP: f64 = 1e-6;

/// The view sorts whole solids by their centre, so a shank drawn through
/// the nut would cover it seen from above: the parts of a bolt follow one
/// another along its axis.
#[test]
fn parts_of_a_bolt_lie_one_after_another() {
    for sample in samples::ALL {
        let joint = sample.project().expect("sample").joint;
        let scene = scene::build(&joint).expect("scene");
        for (index, solid) in scene.bolts.iter().enumerate() {
            let [low, high] = heights(solid);
            for (other, owner) in scene.bolts.iter().zip(&scene.owners).skip(index + 1) {
                if *owner != scene.owners[index] {
                    continue;
                }
                let [other_low, other_high] = heights(other);
                let overlap = high.min(other_high) - low.max(other_low);
                assert!(overlap < OVERLAP, "{}: bolt {owner}", sample.file);
            }
        }
    }
}
