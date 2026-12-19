// BoltJointCheck - crates/bjc-app/tests/view3d_navigation.rs
// Tests of the 3D view: navigation with mouse, wheel and touchpad.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::app::draw;
use bjc_app::session::Session;
use bjc_app::ui::navigation::Navigation;
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};

/// A point inside the 3D view of the window.
const IN_VIEW: Pos2 = Pos2::new(1100.0, 250.0);

/// One frame of the window. The held modifier keys precede the events.
fn frame(context: &egui::Context, session: &mut Session, events: Vec<Event>, modifiers: Modifiers) {
    let mut all = vec![Event::ModifiersChanged(modifiers)];
    all.extend(events);
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1500.0, 950.0))),
        events: all,
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| draw(ui, session));
    output.textures_delta.clear();
}

fn button(button: PointerButton, pressed: bool, pos: Pos2, modifiers: Modifiers) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers,
    }
}

/// Presses `pressed` in the view, moves the pointer by `travel`, releases it.
fn drag(session: &mut Session, pressed: PointerButton, travel: Vec2, modifiers: Modifiers) {
    let context = egui::Context::default();
    frame(&context, session, vec![], modifiers);
    frame(
        &context,
        session,
        vec![Event::PointerMoved(IN_VIEW)],
        modifiers,
    );
    let down = button(pressed, true, IN_VIEW, modifiers);
    frame(&context, session, vec![down], modifiers);
    for step in 1..=4 {
        let position = IN_VIEW + travel * (step as f32 / 4.0);
        frame(
            &context,
            session,
            vec![Event::PointerMoved(position)],
            modifiers,
        );
    }
    let up = button(pressed, false, IN_VIEW + travel, modifiers);
    frame(&context, session, vec![up], modifiers);
}

#[test]
fn left_drag_turns_the_model() {
    let mut session = Session::default();
    let start = session.camera;
    drag(
        &mut session,
        PointerButton::Primary,
        Vec2::new(80.0, 0.0),
        Modifiers::NONE,
    );
    assert!(session.camera.yaw > start.yaw + 0.3);
    assert_eq!(session.camera.pan, start.pan);
}

#[test]
fn middle_drag_moves_and_with_shift_turns() {
    let mut session = Session::default();
    let start = session.camera;
    drag(
        &mut session,
        PointerButton::Middle,
        Vec2::new(60.0, 20.0),
        Modifiers::NONE,
    );
    assert!(session.camera.pan.x > 30.0);
    assert_eq!(session.camera.yaw, start.yaw);
    drag(
        &mut session,
        PointerButton::Middle,
        Vec2::new(60.0, 0.0),
        Modifiers::SHIFT,
    );
    assert!(session.camera.yaw > start.yaw + 0.2);
}

#[test]
fn right_drag_moves_the_model() {
    let mut session = Session::default();
    drag(
        &mut session,
        PointerButton::Secondary,
        Vec2::new(0.0, 50.0),
        Modifiers::NONE,
    );
    assert!(session.camera.pan.y > 25.0);
}

fn wheel(delta: Vec2, modifiers: Modifiers) -> Event {
    Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers,
    }
}

/// Turns the wheel, or moves two fingers, by `delta` over the view.
fn scroll(session: &mut Session, delta: Vec2, modifiers: Modifiers) {
    let context = egui::Context::default();
    frame(&context, session, vec![], modifiers);
    frame(
        &context,
        session,
        vec![Event::PointerMoved(IN_VIEW)],
        modifiers,
    );
    frame(&context, session, vec![wheel(delta, modifiers)], modifiers);
    frame(&context, session, vec![], modifiers);
}

#[test]
fn wheel_enlarges_the_view() {
    let mut session = Session::default();
    let start = session.camera;
    scroll(&mut session, Vec2::new(0.0, 120.0), Modifiers::NONE);
    assert!(session.camera.zoom > 1.3);
    assert_eq!(session.camera.yaw, start.yaw);
}

#[test]
fn touchpad_turns_moves_and_enlarges() {
    let mut session = Session::default();
    session.navigation = Navigation::Touchpad;
    let start = session.camera;
    scroll(&mut session, Vec2::new(50.0, 0.0), Modifiers::NONE);
    assert!(session.camera.yaw > start.yaw + 0.3);
    assert_eq!(session.camera.zoom, start.zoom);
    assert_eq!(session.camera.pan, start.pan);

    scroll(&mut session, Vec2::new(30.0, 40.0), Modifiers::SHIFT);
    assert_eq!(session.camera.pan, Vec2::new(30.0, 40.0));

    let turned = session.camera.yaw;
    drag(
        &mut session,
        PointerButton::Primary,
        Vec2::new(0.0, 60.0),
        Modifiers::SHIFT,
    );
    assert!(session.camera.pan.y > 70.0);
    drag(
        &mut session,
        PointerButton::Primary,
        Vec2::new(0.0, -60.0),
        Modifiers::CTRL,
    );
    assert!(session.camera.zoom > 1.2);
    assert_eq!(session.camera.yaw, turned);
}

#[test]
fn double_click_fits_the_view() {
    let mut session = Session::default();
    session.camera.zoom_about(3.0, Vec2::new(40.0, 10.0));
    let context = egui::Context::default();
    frame(&context, &mut session, vec![], Modifiers::NONE);
    frame(
        &context,
        &mut session,
        vec![Event::PointerMoved(IN_VIEW)],
        Modifiers::NONE,
    );
    for _ in 0..2 {
        let down = button(PointerButton::Primary, true, IN_VIEW, Modifiers::NONE);
        let up = button(PointerButton::Primary, false, IN_VIEW, Modifiers::NONE);
        frame(&context, &mut session, vec![down], Modifiers::NONE);
        frame(&context, &mut session, vec![up], Modifiers::NONE);
    }
    assert_eq!(session.camera.zoom, 1.0);
    assert_eq!(session.camera.pan, Vec2::ZERO);
}

#[test]
fn edits_of_the_view_keep_the_confirmation() {
    let mut session = Session::default();
    session.confirm();
    session.camera.turn(Vec2::new(40.0, 10.0));
    assert!(!session.sync());
    assert!(session.is_confirmed());
}
