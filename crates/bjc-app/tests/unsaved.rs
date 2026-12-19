// BoltJointCheck - crates/bjc-app/tests/unsaved.rs
// Tests of the question on unsaved changes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::app::draw;
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_app::ui::unsaved_dialog;
use bjc_app::unsaved::Pending;
use eframe::egui::{self, Event, Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};

/// Shift of a bolt pattern that makes the input differ from the kept one.
const SHIFT: f64 = 7.0;

fn edited() -> Session {
    let mut session = Session::default();
    session.joint.patterns[0].x += SHIFT;
    session
}

/// Draws one frame and returns the commands sent to the window.
fn frame(
    context: &egui::Context,
    session: &mut Session,
    events: Vec<Event>,
    close: bool,
) -> Vec<ViewportCommand> {
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1500.0, 950.0),
        )),
        events,
        ..Default::default()
    };
    if close {
        let window = input.viewports.entry(ViewportId::ROOT).or_default();
        window.events.push(ViewportEvent::Close);
    }
    let mut output = context.run_ui(input, |ui| draw(ui, session));
    // No renderer takes the font texture here.
    output.textures_delta.clear();
    let window = output.viewport_output.remove(&ViewportId::ROOT);
    window.map_or_else(Vec::new, |window| window.commands)
}

fn holds_open(commands: &[ViewportCommand]) -> bool {
    let cancel = |command: &ViewportCommand| matches!(command, ViewportCommand::CancelClose);
    commands.iter().any(cancel)
}

fn closes(commands: &[ViewportCommand]) -> bool {
    let close = |command: &ViewportCommand| matches!(command, ViewportCommand::Close);
    commands.iter().any(close)
}

fn escape() -> Vec<Event> {
    let event = |pressed| Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    vec![event(true), event(false)]
}

#[test]
fn start_input_and_loaded_sample_have_no_changes() {
    let mut session = Session::default();
    assert!(!session.modified());
    session.joint.patterns[0].x += SHIFT;
    assert!(session.modified());
    session.show_sample(&samples::ROW).expect("sample");
    assert!(!session.modified());
}

#[test]
fn saving_and_opening_take_the_changes_as_kept() {
    let folder =
        std::env::temp_dir().join(format!("boltjointcheck-unsaved-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let path = folder.join("joint.bjc");
    let mut session = edited();
    session.save(&path).expect("saved");
    assert!(!session.modified());
    session.joint.patterns[0].x += SHIFT;
    assert!(session.modified());
    session.open(&path).expect("opened");
    assert!(!session.modified());
    std::fs::remove_dir_all(&folder).expect("removed");
}

#[test]
fn undo_back_to_the_kept_input_leaves_no_change() {
    let mut session = Session::default();
    session.settle(false);
    session.joint.patterns[0].x += SHIFT;
    session.settle(false);
    assert!(session.modified());
    assert!(session.undo());
    assert!(!session.modified());
}

#[test]
fn drawing_the_window_changes_no_input() {
    let context = egui::Context::default();
    for sample in samples::ALL {
        let mut session = Session::default();
        session.show_sample(sample).expect("sample");
        frame(&context, &mut session, Vec::new(), false);
        frame(&context, &mut session, Vec::new(), false);
        assert!(!session.modified(), "{}", sample.file);
    }
}

#[test]
fn window_without_changes_closes_at_once() {
    let context = egui::Context::default();
    let mut session = Session::default();
    let commands = frame(&context, &mut session, Vec::new(), true);
    assert!(!holds_open(&commands));
    assert_eq!(session.pending, None);
}

#[test]
fn window_with_changes_stays_open_and_asks() {
    let context = egui::Context::default();
    let mut session = edited();
    let commands = frame(&context, &mut session, Vec::new(), true);
    assert!(holds_open(&commands));
    assert_eq!(session.pending, Some(Pending::Close));
    // The question stays while no answer is given.
    frame(&context, &mut session, Vec::new(), false);
    assert_eq!(session.pending, Some(Pending::Close));
}

#[test]
fn escape_goes_back_to_the_input() {
    let context = egui::Context::default();
    let mut session = edited();
    let input = session.joint.clone();
    frame(&context, &mut session, Vec::new(), true);
    frame(&context, &mut session, Vec::new(), false);
    let commands = frame(&context, &mut session, escape(), false);
    assert!(!closes(&commands));
    assert_eq!(session.pending, None);
    assert_eq!(session.joint, input);
}

#[test]
fn sample_replaces_an_unchanged_input_at_once() {
    let context = egui::Context::default();
    let mut session = Session::default();
    let row = samples::ROW.project().expect("sample").joint;
    unsaved_dialog::request(&context, &mut session, Pending::Sample(&samples::ROW));
    assert_eq!(session.pending, None);
    assert_eq!(session.joint, row);
}

#[test]
fn sample_waits_while_the_input_has_changes() {
    let context = egui::Context::default();
    let mut session = edited();
    let input = session.joint.clone();
    unsaved_dialog::request(&context, &mut session, Pending::Sample(&samples::ROW));
    assert_eq!(session.pending, Some(Pending::Sample(&samples::ROW)));
    assert_eq!(session.joint, input);
}

#[test]
fn close_after_the_answer_is_not_asked_again() {
    let context = egui::Context::default();
    let mut session = edited();
    session.closing = true;
    let commands = frame(&context, &mut session, Vec::new(), true);
    assert!(!holds_open(&commands));
    assert_eq!(session.pending, None);
}
