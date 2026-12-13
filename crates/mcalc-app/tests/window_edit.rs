// MCalc - crates/mcalc-app/tests/window_edit.rs
// Tests of the window with fittings and with undo and redo by keys.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui::{self, Event, Key, Modifiers};
use mcalc_app::app::draw;
use mcalc_app::samples;
use mcalc_app::session::Session;
use mcalc_core::assembly::JointKind;
use mcalc_core::calc::CalcKind;
use mcalc_core::fittings::Washer;

/// Limiting surface pressure of the washers in MPa.
const LIMIT_PRESSURE: f64 = 700.0;

fn frame(context: &egui::Context, session: &mut Session, events: Vec<Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1500.0, 950.0),
        )),
        events,
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| draw(ui, session));
    assert!(!output.shapes.is_empty());
    // No renderer takes the font texture here.
    output.textures_delta.clear();
}

fn key(key: Key, shift: bool) -> Vec<Event> {
    let modifiers = Modifiers {
        ctrl: true,
        command: true,
        shift,
        ..Default::default()
    };
    let event = |pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    };
    vec![event(true), event(false)]
}

#[test]
fn window_draws_nut_and_washers() {
    let context = egui::Context::default();
    let mut session = Session::default();
    assert_eq!(session.joint.assembly.joint_kind, JointKind::Through);
    let fastener = &mut session.joint.fasteners[0];
    fastener.washer_head = Some(Washer::for_size(10.0, LIMIT_PRESSURE));
    fastener.washer_nut = Some(Washer::for_size(10.0, LIMIT_PRESSURE));
    frame(&context, &mut session, Vec::new());
    session.confirm();
    frame(&context, &mut session, Vec::new());
    let checked = session.checked().expect("checked");
    assert!(checked.runs.iter().all(|run| run.outcome.is_ok()));
}

#[test]
fn default_selection_leaves_the_row_model_to_the_row_example() {
    let mut session = Session::default();
    let enabled = |session: &Session| {
        let chosen = session.selections.iter().filter(|entry| entry.enabled);
        chosen.map(|entry| entry.kind).collect::<Vec<CalcKind>>()
    };
    assert!(!enabled(&session).contains(&CalcKind::BeddedBeam));
    session.show_sample(&samples::ROW).expect("sample");
    assert_eq!(enabled(&session), CalcKind::ALL);
    let context = egui::Context::default();
    session.confirm();
    frame(&context, &mut session, Vec::new());
    assert!(session.is_confirmed());
}

#[test]
fn keys_undo_and_redo_an_edit() {
    let context = egui::Context::default();
    let mut session = Session::default();
    let start = session.joint.clone();
    frame(&context, &mut session, Vec::new());
    session.joint.patterns[0].x += 2.0;
    frame(&context, &mut session, Vec::new());
    session.joint.patterns.pop();
    frame(&context, &mut session, Vec::new());
    let edited = session.joint.clone();

    frame(&context, &mut session, key(Key::Z, false));
    assert_eq!(session.joint.patterns.len(), start.patterns.len());
    frame(&context, &mut session, key(Key::Z, false));
    assert_eq!(session.joint, start);
    frame(&context, &mut session, key(Key::Z, false));
    assert_eq!(session.joint, start);
    frame(&context, &mut session, key(Key::Y, false));
    frame(&context, &mut session, key(Key::Z, true));
    assert_eq!(session.joint, edited);
}

#[test]
fn undo_reaches_back_over_a_loaded_example() {
    let context = egui::Context::default();
    let mut session = Session::default();
    frame(&context, &mut session, Vec::new());
    session.show_sample(&samples::ROW).expect("sample");
    frame(&context, &mut session, Vec::new());
    let row = samples::ROW.project().expect("sample").joint;
    assert_eq!(session.joint, row);
    frame(&context, &mut session, key(Key::Z, false));
    assert_eq!(session.joint, Session::default().joint);
}
