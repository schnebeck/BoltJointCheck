// MCalc - crates/mcalc-app/tests/window_patterns.rs
// Tests of the window with bolt patterns, materials and a counterbore.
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
use mcalc_app::ui::pattern_wizard;
use mcalc_app::ui::scene;
use mcalc_core::assembly::Counterbore;
use mcalc_core::model::{Joint, Layout, Pattern};

/// Depth of the counterbore of the tests in mm.
const DEPTH: f64 = 7.0;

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
    // No renderer takes the font texture here.
    output.textures_delta.clear();
}

fn pattern(name: &str, layout: Layout) -> Pattern {
    Pattern {
        layout,
        ..Pattern::single(name, 0.0, 0.0)
    }
}

#[test]
fn window_draws_every_layout_and_leaves_the_input_as_it_is() {
    let context = egui::Context::default();
    let mut session = Session::default();
    session.joint.patterns = vec![
        pattern("A", Layout::Single),
        pattern(
            "B",
            Layout::Line {
                count: 3,
                spacing: 20.0,
                angle: 90.0,
            },
        ),
        pattern(
            "C",
            Layout::Grid {
                count_x: 2,
                count_z: 3,
                spacing_x: 15.0,
                spacing_z: 25.0,
            },
        ),
        pattern(
            "D",
            Layout::Circle {
                count: 5,
                diameter: 60.0,
                angle: 10.0,
            },
        ),
    ];
    let joint = session.joint.clone();
    assert_eq!(joint.bolts().len(), 1 + 3 + 6 + 5);
    frame(&context, &mut session);
    frame(&context, &mut session);
    assert_eq!(session.joint, joint);
}

#[test]
fn flange_sample_runs_with_a_counterbore() {
    let context = egui::Context::default();
    let mut session = Session::default();
    session.show_sample(&samples::FLANGE).expect("sample");
    assert_eq!(session.joint.bolts().len(), 8);
    let head = session.joint.fasteners[0].head_diameter;
    session.joint.fasteners[0].counterbore = Some(Counterbore {
        depth: DEPTH,
        diameter: head + 1.0,
    });
    frame(&context, &mut session);
    session.confirm();
    frame(&context, &mut session);
    assert!(session.is_confirmed());
    let runs = &session.checked().expect("checked").runs;
    assert!(runs.iter().all(|run| run.outcome.is_ok()));
}

/// Height of the upper head face of the first bolt.
fn top(joint: &Joint) -> f64 {
    let scene = scene::build(joint).expect("scene");
    scene.marks[0].top[1]
}

#[test]
fn counterbore_sinks_the_head_in_the_scene() {
    let mut joint = samples::FLANGE.project().expect("sample").joint;
    let flush = top(&joint);
    let head = joint.fasteners[0].head_diameter;
    joint.fasteners[0].counterbore = Some(Counterbore {
        depth: DEPTH,
        diameter: head + 1.0,
    });
    assert!((flush - top(&joint) - DEPTH).abs() < 1e-9);
}

#[test]
fn wizard_starts_with_a_bolt_circle_of_the_type_in_use() {
    let mut joint = samples::FLANGE.project().expect("sample").joint;
    let copy = joint.copy_fastener(0).expect("copy");
    joint.patterns[0].fastener = copy;
    let draft = pattern_wizard::start(&joint.patterns);
    assert!(matches!(draft.layout, Layout::Circle { .. }));
    assert_eq!(draft.fastener, copy);
    let bolts = draft.bolts(&joint.fasteners);
    assert!(bolts.len() > 1);
    assert_eq!(bolts[0].diameter, joint.fasteners[copy].diameter);
}

#[test]
fn wizard_adds_a_row_or_replaces_its_own() {
    let mut patterns = vec![pattern("A", Layout::Single)];
    let draft = pattern_wizard::start(&patterns);
    pattern_wizard::place(&mut patterns, draft.clone(), None);
    assert_eq!(patterns.len(), 2);
    assert_eq!(patterns[1], draft);
    pattern_wizard::place(&mut patterns, draft.clone(), Some(0));
    assert_eq!(patterns.len(), 2);
    assert_eq!(patterns[0], draft);
}

#[test]
fn open_wizard_is_drawn_and_leaves_the_table_until_it_is_confirmed() {
    let context = egui::Context::default();
    let mut session = Session::default();
    let joint = session.joint.clone();
    frame(&context, &mut session);
    pattern_wizard::open_new(&context, &session.joint.patterns);
    frame(&context, &mut session);
    pattern_wizard::open_row(&context, 0, &session.joint.patterns[0]);
    frame(&context, &mut session);
    frame(&context, &mut session);
    assert_eq!(session.joint, joint);
}

#[test]
fn dissolved_row_becomes_single_bolts_at_the_same_places() {
    let mut joint = samples::FLANGE.project().expect("sample").joint;
    let bolts = joint.bolts();
    pattern_wizard::dissolve(&mut joint.patterns, 0);
    assert_eq!(joint.patterns.len(), 8);
    assert!(joint
        .patterns
        .iter()
        .all(|row| row.layout == Layout::Single));
    assert_eq!(joint.bolts(), bolts);
}
