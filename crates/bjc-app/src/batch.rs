// BoltJointCheck - crates/bjc-app/src/batch.rs
// Calculation of a project file without a window.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `boltjointcheck --report joint.bjc result.pdf` opens the project, runs
//! its calculations and writes the report; with the extension csv it writes
//! the tables. The exit code tells a script how the verification went.

use std::ffi::OsString;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use bjc_core::validate::Severity;

use crate::i18n::fill;
use crate::messages::issue_text;
use crate::report::{self, csv, Meta};
use crate::session::Session;
use crate::verdict::{self, Outcome};

pub const FLAG: &str = "--report";
/// Option with the longest time in seconds that the calculation may take.
pub const LIMIT_FLAG: &str = "--limit";

/// Every check is fulfilled.
pub const FULFILLED: i32 = 0;
/// The report is written, but a check fails or asks for a judgement.
pub const NOT_FULFILLED: i32 = 1;
/// The arguments do not name one input and one output.
pub const USAGE: i32 = 2;
/// The input cannot be read or has errors, or the report cannot be written.
pub const NO_REPORT: i32 = 3;
/// The time is over.
pub const TOO_LONG: i32 = 4;

const USAGE_TEXT: &str =
    "usage: boltjointcheck --report <project.bjc> <result.pdf|result.csv> [--limit <seconds>]";
const PDF: &str = "pdf";
/// Longest time without the option, in seconds.
const USUAL_LIMIT: u64 = 3600;
/// Interval at which the answer of a running calculation is looked for.
const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// Interval of the sign of life while a calculation runs.
const LIFE_INTERVAL: Duration = Duration::from_secs(10);

/// What a call without a window asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub input: PathBuf,
    pub output: PathBuf,
    pub limit: Duration,
}

pub fn requested(arguments: &[OsString]) -> bool {
    arguments.iter().any(|word| word == FLAG)
}

fn writable(path: &std::path::Path) -> bool {
    let extension = path.extension().and_then(|found| found.to_str());
    csv::is_named(path) || extension.is_some_and(|found| found.eq_ignore_ascii_case(PDF))
}

/// The job that the arguments behind the program name describe.
pub fn job(arguments: &[OsString]) -> Option<Job> {
    let mut files = Vec::new();
    let mut limit = Duration::from_secs(USUAL_LIMIT);
    let mut words = arguments.iter().skip(1);
    while let Some(word) = words.next() {
        if word == LIMIT_FLAG {
            let seconds = words.next()?.to_str()?.parse().ok()?;
            limit = Duration::from_secs(seconds);
        } else if word != FLAG {
            files.push(PathBuf::from(word));
        }
    }
    let [input, output] = <[PathBuf; 2]>::try_from(files).ok()?;
    writable(&output).then_some(Job {
        input,
        output,
        limit,
    })
}

/// Waits for the calculations; false when the time is over before.
pub(crate) fn finished(session: &mut Session, limit: Duration) -> bool {
    let start = Instant::now();
    let mut told = start;
    session.poll();
    while session.computes() {
        if start.elapsed() > limit {
            session.cancel();
            return false;
        }
        if told.elapsed() > LIFE_INTERVAL {
            told = Instant::now();
            eprintln!("calculating, {} s", start.elapsed().as_secs());
        }
        thread::sleep(POLL_INTERVAL);
        session.poll();
    }
    true
}

/// Writes the findings of the input; true when one of them is an error.
fn told_issues(session: &Session) -> bool {
    let issues = session.checked().map_or(&[][..], |checked| &checked.issues);
    for issue in issues {
        eprintln!("{}", issue_text(issue));
    }
    issues
        .iter()
        .any(|issue| issue.kind.severity() == Severity::Error)
}

/// The verdict on the standard output, and the exit code that follows.
fn told_verdict(session: &Session) -> i32 {
    let found = session
        .checked()
        .and_then(|checked| verdict::of(session, checked));
    let Some(found) = found else {
        return NOT_FULFILLED;
    };
    println!("{}", found.headline);
    for line in &found.lines {
        println!("  {line}");
    }
    match found.outcome {
        Outcome::Passed => FULFILLED,
        _ => NOT_FULFILLED,
    }
}

/// Runs the job and returns the exit code.
pub fn run(job: &Job) -> i32 {
    let mut session = Session::default();
    if let Err(error) = session.open(&job.input) {
        eprintln!(
            "{}",
            crate::file_messages::project_error(&job.input, &error)
        );
        return NO_REPORT;
    }
    session.confirm();
    if told_issues(&session) {
        return NO_REPORT;
    }
    if !finished(&mut session, job.limit) {
        eprintln!("stopped after {} s", job.limit.as_secs());
        return TOO_LONG;
    }
    if let Err(error) = report::write(&job.output, &session, &Meta::now(&session)) {
        eprintln!(
            "{}",
            crate::file_messages::report_error(&job.output, &error)
        );
        return NO_REPORT;
    }
    let code = told_verdict(&session);
    let written = job.output.display().to_string();
    println!("{}", fill("file.report_written", &[&written]));
    code
}

/// Runs what the arguments ask for and returns the exit code.
pub fn from_arguments(arguments: &[OsString]) -> i32 {
    match job(arguments) {
        Some(job) => run(&job),
        None => {
            eprintln!("{USAGE_TEXT}");
            USAGE
        }
    }
}
