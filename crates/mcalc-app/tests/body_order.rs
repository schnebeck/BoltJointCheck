// MCalc - crates/mcalc-app/tests/body_order.rs
// Tests of reordering the bodies: steps of undo, scene and window.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui;
use mcalc_app::app::draw;
use mcalc_app::samples;
use mcalc_app::session::Session;
use mcalc_app::ui::scene;
use mcalc_app::ui::solid::Solid;
use mcalc_core::fem::{BodyFace, Face};
use mcalc_core::model::Joint;

fn frame(context: &egui::Context, session: &mut Session) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1500.0, 950.0),
        )),
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| draw(ui, session));
    assert!(!output.shapes.is_empty());
    output.textures_delta.clear();
}

/// Lowest and highest y of a solid.
fn heights(solid: &Solid) -> [f64; 2] {
    let points = solid.patches.iter().flat_map(|patch| &patch.points);
    let mut span = [f64::INFINITY, f64::NEG_INFINITY];
    for point in points {
        span[0] = span[0].min(point[1]);
        span[1] = span[1].max(point[1]);
    }
    span
}

#[test]
fn the_scene_stacks_the_bodies_in_their_order() {
    let mut joint = Joint::example();
    let thickness = [joint.bodies[0].thickness, joint.bodies[1].thickness];
    assert_ne!(thickness[0], thickness[1]);
    let before = scene::build(&joint).expect("scene");
    assert_eq!(heights(&before.bodies[0]), [-thickness[0], 0.0]);
    assert_eq!(heights(&before.bodies[1]), [0.0, thickness[1]]);
    assert!(joint.swap_bodies(0, 1));
    let after = scene::build(&joint).expect("scene");
    assert_eq!(heights(&after.bodies[0]), [-thickness[1], 0.0]);
    assert_eq!(heights(&after.bodies[1]), [0.0, thickness[0]]);
}

#[test]
fn undo_and_redo_restore_order_and_named_faces() {
    let mut session = Session::default();
    session.show_sample(&samples::FLANGE).expect("sample");
    session.settle(false);
    let before = session.joint.clone();
    let held = before.fem.support.expect("the sample names its support");
    assert!(session.joint.swap_bodies(0, 1));
    session.settle(false);
    let swapped = session.joint.clone();
    let follows = BodyFace {
        body: 1 - held.body,
        face: held.face,
    };
    assert_eq!(swapped.fem.support, Some(follows));
    assert_eq!(swapped.bodies[0].name, before.bodies[1].name);
    assert!(session.undo());
    assert_eq!(session.joint, before);
    assert!(session.redo());
    assert_eq!(session.joint, swapped);
}

#[test]
fn the_window_draws_the_reordered_joint_and_calculates_it() {
    let context = egui::Context::default();
    let mut session = Session::default();
    frame(&context, &mut session);
    assert!(session.joint.swap_bodies(0, 1));
    session.joint.fem.support = Some(BodyFace {
        body: 1,
        face: Face::Outer,
    });
    frame(&context, &mut session);
    session.confirm();
    frame(&context, &mut session);
    let checked = session.checked().expect("checked");
    assert!(checked.is_confirmed());
    assert!(checked.runs.iter().all(|run| run.outcome.is_ok()));
}
