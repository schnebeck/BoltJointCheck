// BoltJointCheck - crates/bjc-app/examples/report.rs
// Writes the report of the start joint, of a sample or of a project file to the given PDF file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bjc_app::fem_progress::log_line;
use bjc_app::fem_run::State;
use bjc_app::i18n::tr;
use bjc_app::messages::issue_text;
use bjc_app::report::{self, Meta};
use bjc_app::samples;
use bjc_app::session::Session;
use chrono::Local;

/// Puts the input into the session: a sample by its number from 1, or a
/// project file by its path.
fn load(session: &mut Session, choice: &str) -> Result<(), String> {
    let Ok(number) = choice.parse::<usize>() else {
        let opened = session.open(Path::new(choice));
        return opened.map_err(|error| format!("no project {choice}: {error:?}"));
    };
    let sample = number.checked_sub(1).and_then(|at| samples::ALL.get(at));
    let sample = sample.ok_or(format!(
        "no sample {choice}; there are {}",
        samples::ALL.len()
    ))?;
    let shown = session.show_sample(sample);
    shown.map_err(|error| format!("no sample: {error:?}"))
}

/// Variables with the name and the company that go on the report.
const AUTHOR: &str = "BJC_REPORT_AUTHOR";
const COMPANY: &str = "BJC_REPORT_COMPANY";

/// Longest wait for the finite element calculation.
const FEM_LIMIT: Duration = Duration::from_secs(1200);
const FEM_STEP: Duration = Duration::from_millis(200);
const FEM_PROGRESS: Duration = Duration::from_secs(5);

/// Waits for the answers of the finite element workers and tells the time
/// meanwhile. False if the limit ends the wait.
fn await_fem(session: &mut Session) -> bool {
    let started = Instant::now();
    let mut told = Duration::ZERO;
    session.poll();
    while session.computes() {
        session.poll();
        let waited = started.elapsed();
        if waited > FEM_LIMIT {
            return false;
        }
        if waited >= told + FEM_PROGRESS {
            told = waited;
            eprintln!("{}", fem_line(session, waited));
        }
        sleep(FEM_STEP);
    }
    true
}

/// The time and, while the calculation runs, its step and round.
fn fem_line(session: &Session, waited: Duration) -> String {
    match session.fem.state() {
        State::Running {
            seconds,
            progress: Some(progress),
        } => log_line(seconds, &progress),
        _ => format!("finite elements: {} s", waited.as_secs()),
    }
}

fn main() -> ExitCode {
    let Some(target) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("usage: report <file> [number of the sample, from 1 | project file] [fem]");
        return ExitCode::FAILURE;
    };
    let mut session = Session::default();
    if let Some(choice) = std::env::args().nth(2) {
        if let Err(message) = load(&mut session, &choice) {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    }
    session.author.name = std::env::var(AUTHOR).unwrap_or_default();
    session.author.company = std::env::var(COMPANY).unwrap_or_default();
    session.fem.enabled = std::env::args().nth(3).as_deref() == Some("fem");
    session.confirm();
    if !await_fem(&mut session) {
        eprintln!("no answer of the finite element calculation within the limit");
        return ExitCode::FAILURE;
    }
    for issue in session.checked().map_or(&[][..], |checked| &checked.issues) {
        eprintln!("{}", issue_text(issue));
    }
    let meta = Meta {
        file: session.file_name(),
        date: Local::now().format(tr("format.date")).to_string(),
    };
    let content = report::blocks(&session, &meta).unwrap_or_default();
    for fault in report::faults(&content).unwrap_or_default() {
        eprintln!("page break: {fault:?}");
    }
    match report::write(&target, &session, &meta) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("no report: {error:?}");
            ExitCode::FAILURE
        }
    }
}
