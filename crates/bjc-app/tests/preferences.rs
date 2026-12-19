// BoltJointCheck - crates/bjc-app/tests/preferences.rs
// The kept settings carry methods, shown loads and solver over to a new session.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::preferences::Preferences;
use bjc_app::session::Session;
use bjc_core::fem::MeshLevel;

fn changed() -> Session {
    let mut session = Session::default();
    session.selections[0].enabled = !session.selections[0].enabled;
    session.shown.loads = !session.shown.loads;
    session.joint.fem.mesh = MeshLevel::Fine;
    session.joint.fem.preload = Some(12_345.0);
    session.author.name = "First Person".to_string();
    session
}

#[test]
fn a_new_session_takes_over_the_kept_settings() {
    let old = changed();
    let kept = Preferences::of(&old);
    let mut new = Session::default();
    kept.apply(&mut new, true);
    assert_eq!(new.selections[0].enabled, old.selections[0].enabled);
    assert_eq!(new.shown.loads, old.shown.loads);
    assert_eq!(new.joint.fem.mesh, MeshLevel::Fine);
    assert_eq!(new.author, old.author);
    // The preload belongs to the project.
    assert_eq!(new.joint.fem.preload, Session::default().joint.fem.preload);
}

#[test]
fn an_opened_project_keeps_its_own_solver_settings() {
    let kept = Preferences::of(&changed());
    let mut new = Session::default();
    kept.apply(&mut new, false);
    assert_eq!(new.joint.fem.mesh, Session::default().joint.fem.mesh);
}

#[test]
fn the_settings_survive_the_text_of_the_storage() {
    let kept = Preferences::of(&changed());
    let text = ron::to_string(&kept).expect("text");
    let back: Preferences = ron::from_str(&text).expect("settings");
    assert_eq!(back.methods, kept.methods);
    assert_eq!(back.solver, kept.solver);
    assert_eq!(back.author, kept.author);
}
