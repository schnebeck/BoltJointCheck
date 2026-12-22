// BoltJointCheck - crates/bjc-app/tests/evidence.rs
// The runs that back up a result follow it and end with the input.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use std::time::Instant;

use bjc_app::evidence::Evidence;
use bjc_app::i18n::tr;
use bjc_app::mesh_change::mesh_change;
use bjc_app::proofs::{self, Found, MESH_LIMIT};
use bjc_app::report::{self, Block, Meta};
use bjc_app::samples::COUNTERSUNK;
use bjc_app::session::Session;
use bjc_app::verdict::CHECKS;
use bjc_core::model::Joint;
use bjc_core::table::{Cell, ResultTable};
use bjc_fem::result::Analysis;
use bjc_fem::{Finding, Stop};
use fem_common::{enabled, quick, STEP, WAIT_LIMIT};

fn refusing(_: &Joint, _: &Stop) -> Result<Analysis, Finding> {
    Err(Finding::Contact { rounds: 40 })
}

fn settle(session: &mut Session) {
    let started = Instant::now();
    session.poll();
    while session.computes() {
        assert!(started.elapsed() < WAIT_LIMIT, "no answer of the workers");
        std::thread::sleep(STEP);
        session.poll();
    }
}

fn countersunk(evidence: Evidence) -> Session {
    let mut session = Session::default();
    session.fem = enabled(quick);
    session.evidence = evidence;
    session.show_sample(&COUNTERSUNK).expect("sample");
    session.confirm();
    session
}

fn found(session: &Session) -> Vec<Found> {
    let proofs = proofs::of(session);
    proofs.iter().map(|proof| proof.found).collect()
}

#[test]
fn a_joint_outside_the_model_calculation_gets_both_runs() {
    let mut session = countersunk(Evidence::with_solver(quick));
    assert!(session.evidence.is_open());
    settle(&mut session);
    assert!(!session.evidence.is_open());
    // Every run of the test gives the same loads, far from the pull.
    assert_eq!(found(&session), [Found::Holds, Found::Holds, Found::Fails]);
}

#[test]
fn a_covered_joint_needs_no_further_run() {
    let mut session = Session::default();
    session.fem = enabled(quick);
    session.evidence = Evidence::with_solver(quick);
    session.confirm();
    settle(&mut session);
    assert!(!session.evidence.is_open());
    assert_eq!(found(&session), [Found::Holds]);
}

#[test]
fn a_run_without_result_leaves_its_proof_missing() {
    let mut session = countersunk(Evidence::with_solver(refusing));
    settle(&mut session);
    assert_eq!(
        found(&session),
        [Found::Holds, Found::Missing, Found::Missing]
    );
}

#[test]
fn a_cancelled_run_does_not_start_again() {
    let mut session = countersunk(Evidence::with_solver(fem_common::slow));
    let started = Instant::now();
    while !session.evidence.waits() {
        assert!(started.elapsed() < WAIT_LIMIT, "no run");
        session.poll();
    }
    session.cancel();
    settle(&mut session);
    assert_eq!(
        found(&session),
        [Found::Holds, Found::Missing, Found::Missing]
    );
    let values: Vec<String> = proofs::of(&session)
        .into_iter()
        .map(|proof| proof.value)
        .collect();
    assert_eq!(values[1..], [tr("proof.cancelled"), tr("proof.cancelled")]);
}

#[test]
fn a_changed_input_drops_the_runs() {
    let mut session = countersunk(Evidence::with_solver(quick));
    settle(&mut session);
    session.joint.bodies[0].thickness += 1.0;
    session.sync();
    session.poll();
    assert!(session.evidence.is_open());
    assert!(!session.evidence.waits());
}

#[test]
fn the_report_holds_the_proofs() {
    let mut session = countersunk(Evidence::with_solver(quick));
    settle(&mut session);
    let meta = Meta {
        file: None,
        date: "09.12.2026 01:00".to_string(),
    };
    let blocks = report::blocks(&session, &meta).expect("blocks");
    let title = tr("proof.title");
    let place = blocks
        .iter()
        .position(|block| matches!(block, Block::Heading(text) if text == title));
    let place = place.expect("chapter");
    let Block::Table(table) = &blocks[place + 1] else {
        panic!("no table of the proofs");
    };
    assert_eq!(table.rows.len(), 3);
}

fn checks(safety: f64, verdict: &'static str) -> Vec<ResultTable> {
    let row = vec![
        Cell::text("R8"),
        Cell::Label("sym.yield_safety"),
        Cell::Number(safety),
        Cell::AtLeast(1.0),
        Cell::text(""),
        Cell::Label(verdict),
    ];
    vec![ResultTable {
        title: CHECKS,
        subject: String::new(),
        columns: Vec::new(),
        rows: vec![row],
    }]
}

#[test]
fn the_meshes_are_compared_by_utilisation_and_verdict() {
    let held = "verdict.fulfilled";
    let change = |one, two| mesh_change(&checks(one, held), &checks(two, held));
    assert!(change(1.25, 1.2).expect("change") < MESH_LIMIT);
    assert!(change(1.25, 1.1).expect("change") > MESH_LIMIT);
    // A large reserve may scatter: its utilisation hardly moves.
    assert!(change(180.0, 170.0).expect("change") < MESH_LIMIT);
    let other = checks(1.25, "verdict.failed");
    assert!(mesh_change(&checks(1.25, held), &other).is_err());
}

/// A check that only one of the meshes brings up, such as an interface
/// that opens on the fine mesh alone, is a difference whichever comes first.
#[test]
fn a_check_of_one_mesh_alone_is_a_difference() {
    let one = checks(1.25, "verdict.fulfilled");
    let mut two = one.clone();
    let mut extra = two[0].rows[0].clone();
    extra[1] = Cell::Label("sym.clamp_safety");
    two[0].rows.push(extra);
    assert!(mesh_change(&one, &two).is_err());
    assert!(mesh_change(&two, &one).is_err());
}
