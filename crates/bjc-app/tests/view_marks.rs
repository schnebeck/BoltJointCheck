// BoltJointCheck - crates/bjc-app/tests/view_marks.rs
// Tests of the marks of the 3D view: loads, held face, loads of the bolts.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod drawn;

use bjc_app::app::draw;
use bjc_app::bolt_loads;
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_app::ui::load_marks::Scale;
use bjc_app::ui::{bolt_marks, scene, support_marks};
use bjc_core::calc::rigid;
use bjc_core::fem::{BodyFace, Face};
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

fn length(vector: [f64; 3]) -> f64 {
    dot(vector, vector).sqrt()
}

/// Texts of one frame of the whole window.
fn frame(context: &egui::Context, session: &mut Session) -> Vec<String> {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1500.0, 950.0),
        )),
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| draw(ui, session));
    output.textures_delta.clear();
    let texts = drawn::texts(&output.shapes);
    texts.into_iter().map(|drawn| drawn.text).collect()
}

#[test]
fn a_force_arrow_starts_at_its_point_and_follows_the_force() {
    let large = load([0.0, 3000.0, 4000.0], [0.0; 3]);
    let small = load([-50.0, 0.0, 0.0], [0.0; 3]);
    let joint = joint_with(vec![large.clone(), small.clone()]);
    let scale = Scale::of(&joint, UNIT);
    let arrow = difference(scale.force_tip(&large).expect("tip"), large.point);
    // The largest force gets half the unit, along its direction.
    assert!((length(arrow) - 50.0).abs() < TOLERANCE);
    assert!((arrow[1] / arrow[2] - 0.75).abs() < TOLERANCE);
    let short = difference(scale.force_tip(&small).expect("tip"), small.point);
    assert!(short[0] < 0.0);
    // A force a hundred times smaller keeps a readable arrow.
    assert!(length(short) > 0.4 * length(arrow));
    assert!(length(short) < length(arrow));
    assert!(scale.force_tip(&load([0.0; 3], [1.0, 0.0, 0.0])).is_none());
}

#[test]
fn the_scene_holds_the_marks() {
    let far = load([0.0, 0.0, 9000.0], [0.0; 3]);
    let joint = joint_with(vec![far.clone()]);
    let scene = scene::build(&joint).expect("scene");
    let tip = Scale::of(&joint, scene.mark_unit)
        .force_tip(&far)
        .expect("tip");
    assert!(length(difference(tip, scene.center)) <= scene.radius + TOLERANCE);
    assert!(scene.radius >= scene.mark_unit);
}

#[test]
fn tension_points_away_from_the_head_and_compression_at_it() {
    let top = [5.0, 30.0, -5.0];
    let [tail, tip] = bolt_marks::ends(top, 800.0, 1000.0, UNIT).expect("tension");
    assert_eq!(tail, top);
    assert!(tip[1] > top[1]);
    let [tail, tip] = bolt_marks::ends(top, -1000.0, 1000.0, UNIT).expect("compression");
    assert_eq!(tip, top);
    assert!((tail[1] - top[1] - bolt_marks::ARROW_SHARE * UNIT).abs() < TOLERANCE);
    assert!(bolt_marks::ends(top, 0.0, 1000.0, UNIT).is_none());
    assert!(bolt_marks::ends(top, 0.0, 0.0, UNIT).is_none());
    assert_ne!(bolt_marks::ramp(0.0), bolt_marks::ramp(1.0));
    assert_ne!(bolt_marks::ramp(0.5), bolt_marks::ramp(1.0));
}

#[test]
fn pins_point_at_the_held_face() {
    let mut joint = samples::FLANGE.project().expect("sample").joint;
    let held = joint.fem.support_face();
    assert_eq!(held.face, Face::Outer);
    let body = joint.bodies[held.body].clone();
    let pins = support_marks::pins(&joint);
    assert_eq!(pins.len(), 8);
    for pin in &pins {
        let outwards = [pin.tip[0] - body.x, 0.0, pin.tip[2] - body.z];
        assert!((length(outwards) - body.size_a / 2.0).abs() < TOLERANCE);
        assert!(dot(outwards, pin.along) < 0.0);
    }
    joint.fem.support = Some(BodyFace {
        body: 0,
        face: Face::Bottom,
    });
    let below = support_marks::pins(&joint);
    assert!(below.iter().all(|pin| pin.along == [0.0, 1.0, 0.0]));
    assert!(below
        .iter()
        .all(|pin| pin.tip[1] == -joint.bodies[0].thickness));
    joint.fem.support = Some(BodyFace {
        body: 7,
        face: Face::Top,
    });
    assert!(support_marks::pins(&joint).is_empty());
}

#[test]
fn bolt_loads_belong_to_the_confirmed_input() {
    let mut session = Session::default();
    assert_eq!(bolt_loads::of(&session), None);
    session.confirm();
    let loads = bolt_loads::of(&session).expect("loads");
    let (_, expected) = rigid::distribute(&session.joint).expect("distribution");
    assert_eq!(loads.symbol, "col.axial");
    assert_eq!(loads.values.len(), session.joint.bolts().len());
    for (value, bolt) in loads.values.iter().zip(&expected) {
        assert_eq!(*value, bolt.axial);
    }
    session.joint.loads[0].force[1] += 1.0;
    session.sync();
    assert_eq!(bolt_loads::of(&session), None);
}

#[test]
fn the_window_names_the_loads_and_hides_them_on_demand() {
    let context = egui::Context::default();
    let mut session = Session::default();
    let is_force = |text: &String| text.starts_with("L1: F = 8544");
    // The table of results carries the same symbol in its header, so the
    // scale shows as the one occurrence that comes and goes with the switch.
    let scales = |texts: &[String]| texts.iter().filter(|text| *text == "FA in N").count();
    let texts = frame(&context, &mut session);
    assert!(texts.iter().any(is_force), "{texts:?}");
    assert_eq!(scales(&texts), 0);
    session.confirm();
    frame(&context, &mut session);
    let shown = scales(&frame(&context, &mut session));
    session.shown.bolt_loads = false;
    let hidden = scales(&frame(&context, &mut session));
    assert_eq!(shown, hidden + 1, "shown {shown}, hidden {hidden}");
    session.shown.loads = false;
    let texts = frame(&context, &mut session);
    assert!(!texts.iter().any(is_force));
    assert_eq!(scales(&texts), hidden);
}

#[test]
fn tags_are_readable_on_a_light_ground() {
    let light = |color: egui::Color32| {
        let share = |value: u8| (f64::from(value) / 255.0).powf(2.2);
        0.2126 * share(color.r()) + 0.7152 * share(color.g()) + 0.0722 * share(color.b())
    };
    for step in 0..=20 {
        let color = bolt_marks::ramp(f64::from(step) / 20.0);
        assert_eq!(bolt_marks::text_color(color, true), color);
        let contrast = 1.05 / (light(bolt_marks::text_color(color, false)) + 0.05);
        assert!(contrast >= 4.5, "{step}: {contrast}");
    }
}
