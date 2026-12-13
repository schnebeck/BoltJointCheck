// MCalc - crates/mcalc-app/tests/window.rs
// The window content is drawn without a display; confirmation follows the input.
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
use mcalc_core::calc::CalcKind;
use mcalc_core::model::Joint;

const FRAMES: usize = 3;

fn draw_frames(session: &mut Session) {
    let context = egui::Context::default();
    for _ in 0..FRAMES {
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
}

#[test]
fn window_draws_in_every_state() {
    let mut session = Session::default();
    draw_frames(&mut session);

    session.confirm();
    draw_frames(&mut session);
    assert!(session.is_confirmed());

    session.joint = Joint::default();
    draw_frames(&mut session);
    session.confirm();
    draw_frames(&mut session);
    assert!(!session.is_confirmed());
}

#[test]
fn editing_withdraws_the_confirmation() {
    let mut session = Session::default();
    session.show_sample(&samples::ROW).expect("sample");
    session.confirm();
    assert!(session.is_confirmed());
    let run_count = session.checked().map(|checked| checked.runs.len());
    assert_eq!(run_count, Some(CalcKind::ALL.len()));
    assert!(!session.sync());

    session.joint.patterns[0].x += 1.0;
    assert!(session.sync());
    assert!(session.checked().is_none());
}

#[test]
fn deselected_calculation_does_not_run() {
    let mut session = Session::default();
    session.show_sample(&samples::ROW).expect("sample");
    session.selections[1].enabled = false;
    session.confirm();
    assert!(session.is_confirmed());
    let kinds: Vec<CalcKind> = session
        .checked()
        .map(|checked| checked.runs.iter().map(|run| run.kind).collect())
        .unwrap_or_default();
    assert_eq!(kinds, [CalcKind::RigidBody, CalcKind::BeddedBeam]);
}

#[test]
fn geometry_error_blocks_the_calculations() {
    let mut session = Session::default();
    session.joint.patterns[0].z = 500.0;
    session.confirm();
    let checked = session
        .checked()
        .expect("confirmation leaves a check result");
    assert!(!checked.is_confirmed());
    assert!(checked.runs.is_empty());
}
