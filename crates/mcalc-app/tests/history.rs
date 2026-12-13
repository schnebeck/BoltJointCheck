// MCalc - crates/mcalc-app/tests/history.rs
// Tests of undo and redo of the input.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_app::history::{History, LIMIT};
use mcalc_app::samples;
use mcalc_app::session::Session;
use mcalc_core::model::Joint;

#[test]
fn undo_and_redo_walk_through_the_steps() {
    let mut joint = Joint::example();
    let start = joint.clone();
    let mut history = History::new(&joint);
    assert!(!history.can_undo(&joint));
    joint.patterns[0].x = 1.0;
    history.note(&joint, false);
    let first = joint.clone();
    joint.patterns.pop();
    history.note(&joint, false);
    let second = joint.clone();

    assert!(history.undo(&mut joint));
    assert_eq!(joint, first);
    assert!(history.undo(&mut joint));
    assert_eq!(joint, start);
    assert!(!history.undo(&mut joint));
    assert!(history.redo(&mut joint));
    assert!(history.redo(&mut joint));
    assert_eq!(joint, second);
    assert!(!history.redo(&mut joint));
}

#[test]
fn edit_under_way_becomes_one_step() {
    let mut joint = Joint::example();
    let start = joint.clone();
    let mut history = History::new(&joint);
    for travel in 1..=20 {
        joint.patterns[0].x = f64::from(travel);
        history.note(&joint, true);
    }
    history.note(&joint, false);
    assert!(history.undo(&mut joint));
    assert_eq!(joint, start);
    assert!(!history.can_undo(&joint));
}

#[test]
fn change_not_yet_noted_is_undone_as_well() {
    let mut joint = Joint::example();
    let start = joint.clone();
    let mut history = History::new(&joint);
    joint.patterns[0].name = "A".to_string();
    history.note(&joint, true);
    assert!(history.can_undo(&joint));
    assert!(history.undo(&mut joint));
    assert_eq!(joint, start);
    assert!(history.redo(&mut joint));
    assert_eq!(joint.patterns[0].name, "A");
}

#[test]
fn new_change_ends_the_redo_steps() {
    let mut joint = Joint::example();
    let mut history = History::new(&joint);
    joint.patterns[0].x = 1.0;
    history.note(&joint, false);
    assert!(history.undo(&mut joint));
    assert!(history.can_redo(&joint));
    joint.patterns[0].z = 2.0;
    assert!(!history.can_redo(&joint));
    history.note(&joint, false);
    assert!(!history.redo(&mut joint));
    assert!(history.undo(&mut joint));
    assert_eq!(joint, Joint::example());
}

#[test]
fn oldest_steps_are_dropped_beyond_the_limit() {
    let mut joint = Joint::example();
    let mut history = History::new(&joint);
    for step in 1..=LIMIT + 5 {
        joint.patterns[0].x = step as f64;
        history.note(&joint, false);
    }
    let mut undone = 0;
    while history.undo(&mut joint) {
        undone += 1;
        assert!(undone <= LIMIT);
    }
    assert_eq!(undone, LIMIT);
    assert_eq!(joint.patterns[0].x, 5.0);
}

#[test]
fn session_undoes_rows_examples_and_withdraws_the_confirmation() {
    let mut session = Session::default();
    let start = session.joint.clone();
    session.joint.bodies.remove(1);
    session.settle(false);
    session.show_sample(&samples::ROW).expect("sample");
    session.settle(false);
    session.confirm();
    assert!(session.is_confirmed());

    assert!(session.undo());
    assert_eq!(session.joint.bodies.len(), 1);
    assert!(session.sync());
    assert!(!session.is_confirmed());
    assert!(session.undo());
    assert_eq!(session.joint, start);
    assert!(!session.can_undo());
    assert!(session.redo());
    assert!(session.redo());
    let row = samples::ROW.project().expect("sample").joint;
    assert_eq!(session.joint, row);
}
