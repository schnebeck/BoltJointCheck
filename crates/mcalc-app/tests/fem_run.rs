// MCalc - crates/mcalc-app/tests/fem_run.rs
// Tests for the worker of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use fem_common::{enabled, quick, settle, slow, thicker};
use mcalc_app::fem_messages::failure_text;
use mcalc_app::fem_run::{Failure, State};
use mcalc_app::report::{self, Block, Meta};
use mcalc_app::session::Session;
use mcalc_core::model::Joint;
use mcalc_fem::result::Analysis;
use mcalc_fem::{Finding, Stop};

fn refusing(_: &Joint, _: &Stop) -> Result<Analysis, Finding> {
    Err(Finding::Contact { rounds: 40 })
}

fn failing(_: &Joint, _: &Stop) -> Result<Analysis, Finding> {
    panic!("worker test");
}

#[test]
fn worker_hands_its_result_over() {
    let joint = Joint::example();
    let mut run = enabled(quick);
    assert!(matches!(run.state(), State::Idle));
    run.request(&joint, false);
    assert!(run.waits());
    settle(&mut run);
    assert!(!run.waits());
    let analysis = run.analysis().expect("result");
    assert_eq!(analysis.sizes.nodes, joint.bodies[0].thickness as usize);
}

#[test]
fn changed_input_drops_the_result() {
    let joint = Joint::example();
    let mut run = enabled(quick);
    run.request(&joint, false);
    settle(&mut run);
    run.sync(&joint);
    assert!(run.analysis().is_some());
    run.sync(&thicker(&joint));
    assert!(matches!(run.state(), State::Idle));
}

#[test]
fn answer_for_a_changed_input_is_not_shown() {
    let joint = Joint::example();
    let mut run = enabled(slow);
    run.request(&joint, false);
    run.sync(&thicker(&joint));
    assert!(!run.waits());
    settle(&mut run);
    assert!(matches!(run.state(), State::Idle));
}

#[test]
fn second_request_waits_for_the_worker_and_wins() {
    let joint = Joint::example();
    let changed = thicker(&joint);
    let mut run = enabled(slow);
    run.request(&joint, false);
    run.request(&changed, false);
    settle(&mut run);
    assert!(run.waits(), "the first answer is not the wanted one");
    settle(&mut run);
    let analysis = run.analysis().expect("result of the second request");
    assert_eq!(analysis.sizes.nodes, changed.bodies[0].thickness as usize);
}

#[test]
fn panic_and_refusal_end_as_messages() {
    let joint = Joint::example();
    let mut run = enabled(failing);
    run.request(&joint, false);
    settle(&mut run);
    assert!(matches!(run.state(), State::Done(Err(Failure::Worker))));
    let mut run = enabled(refusing);
    run.request(&joint, false);
    settle(&mut run);
    let State::Done(Err(failure)) = run.state() else {
        panic!("no failure");
    };
    let text = failure_text(failure);
    assert!(text.contains("40"), "{text}");
    assert!(!text.contains('{'), "{text}");
}

#[test]
fn findings_of_the_input_hold_the_run_back() {
    let mut run = enabled(quick);
    run.request(&Joint::example(), true);
    assert!(matches!(run.state(), State::Done(Err(Failure::Input))));
}

#[test]
fn switched_off_calculation_shows_nothing() {
    let joint = Joint::example();
    let mut run = enabled(quick);
    run.request(&joint, false);
    settle(&mut run);
    run.enabled = false;
    run.sync(&joint);
    assert!(matches!(run.state(), State::Idle));
}

fn fem_session() -> Session {
    let mut session = Session::default();
    session.fem = enabled(quick);
    session.confirm();
    settle(&mut session.fem);
    session
}

fn fem_heading(session: &Session) -> bool {
    let meta = Meta {
        file: None,
        date: "09.12.2026 01:00".to_string(),
    };
    let blocks = report::blocks(session, &meta).expect("blocks");
    let title = mcalc_app::i18n::tr("calc.fem");
    let heading = |block: &Block| matches!(block, Block::Heading(text) if text == title);
    blocks.iter().any(heading)
}

#[test]
fn session_runs_the_calculation_on_confirmation_only_when_switched_on() {
    let mut plain = Session::default();
    plain.confirm();
    assert!(!plain.fem.waits());
    assert!(!fem_heading(&plain));
    let mut session = fem_session();
    assert!(session.fem.analysis().is_some());
    assert!(fem_heading(&session));
    session.joint.bodies[0].thickness += 1.0;
    assert!(session.sync());
    assert!(session.fem.analysis().is_none());
}

#[test]
fn switching_the_calculation_withdraws_the_confirmation() {
    let mut session = Session::default();
    session.confirm();
    session.fem.enabled = true;
    assert!(session.sync());
    assert!(!session.is_confirmed());
}
