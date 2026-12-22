// BoltJointCheck - crates/bjc-app/tests/queue_kept.rs
// Test: kept finite element results give the report of the calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use std::time::Instant;

use bjc_app::evidence::Evidence;
use bjc_app::fem_run::Solver;
use bjc_app::queue::kept::{self, Ending, Record, Results};
use bjc_app::report::{self, Block, Meta};
use bjc_app::samples::{Sample, COUNTERSUNK, PATTERN};
use bjc_app::session::Session;
use bjc_core::fem::MeshLevel;
use fem_common::{enabled, quick, STEP};

fn record() -> Record {
    Record {
        program: kept::program(),
        input: "abc".to_string(),
        ending: Ending::Fulfilled,
        detail: "\u{fc}ber".to_string(),
        seconds: 1.5,
        reports: vec!["pdf".to_string()],
        results: String::new(),
        tightest: None,
        margins: Vec::new(),
    }
}

fn session(sample: &Sample) -> Session {
    let mut session = Session::default();
    session.show_sample(sample).expect("sample");
    session.fem.enabled = true;
    session.joint.fem.mesh = MeshLevel::Coarse;
    session
}

/// Every text of the report and the number of its pictures.
fn texts(session: &Session) -> Vec<String> {
    let meta = Meta {
        file: None,
        date: String::new(),
    };
    let blocks = report::blocks(session, &meta).expect("report");
    let text = |block: &Block| match block {
        Block::Title(text) | Block::Heading(text) => text.clone(),
        Block::Text(text) | Block::Point(text) => text.clone(),
        Block::Table(table) => format!("{:?} {:?}", table.head, table.rows),
        Block::Verdict(verdict) => format!("{verdict:?}"),
        Block::Pictures(pictures) => format!("{} pictures", pictures.len()),
        _ => String::new(),
    };
    blocks.iter().map(text).collect()
}

fn kept_like_calculated(sample: &Sample, solver: Option<Solver>) {
    let mut first = session(sample);
    if let Some(solver) = solver {
        first.fem = enabled(solver);
        first.evidence = Evidence::with_solver(solver);
    }
    first.confirm();
    let start = Instant::now();
    first.poll();
    while first.computes() {
        assert!(start.elapsed().as_secs() < 600, "no answer of the solver");
        std::thread::sleep(STEP);
        first.poll();
    }
    let results = Results {
        main: first.fem.outcome().expect("result").clone(),
        backing: first.evidence.backing(),
    };
    let name = format!("bjc-kept-{}-{}.bjcr", sample.key, std::process::id());
    let path = std::env::temp_dir().join(name);
    kept::write(&path, &record(), Some(&results)).expect("written");
    let (_, read) = kept::read(&path).expect("read");
    std::fs::remove_file(&path).expect("removed");
    let mut second = session(sample);
    second.restore(read.expect("results"));
    second.poll();
    assert!(!second.computes(), "a kept result needs no calculation");
    assert_eq!(texts(&first), texts(&second));
    let surface = |session: &Session| session.fem.analysis().expect("result").surface.clone();
    assert_eq!(surface(&first), surface(&second));
}

#[test]
fn a_covered_joint_reads_like_calculated() {
    kept_like_calculated(&PATTERN, None);
}

#[test]
fn a_joint_with_further_runs_reads_like_calculated() {
    kept_like_calculated(&COUNTERSUNK, Some(quick));
}

#[test]
fn a_damaged_or_foreign_file_is_refused() {
    let name = format!("bjc-kept-damaged-{}.bjcr", std::process::id());
    let path = std::env::temp_dir().join(name);
    let results = Results {
        main: Err(bjc_app::fem_run::Failure::Worker),
        backing: Default::default(),
    };
    kept::write(&path, &record(), Some(&results)).expect("written");
    let whole = std::fs::read(&path).expect("file");
    assert_eq!(
        kept::read_record(&path).expect("record").detail,
        "\u{fc}ber"
    );
    let last = whole.len() - 1;
    let mut damaged = whole.clone();
    damaged[last] ^= 1;
    std::fs::write(&path, &damaged).expect("damaged");
    assert!(kept::read(&path).is_err());
    std::fs::write(&path, &whole[..20]).expect("cut");
    assert!(kept::read_record(&path).is_err());
    let foreign = Record {
        program: "another".to_string(),
        ..record()
    };
    kept::write(&path, &foreign, Some(&results)).expect("written");
    assert!(kept::read_record(&path).is_ok());
    assert!(kept::read(&path).is_err());
    std::fs::remove_file(&path).expect("removed");
}
