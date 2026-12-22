// BoltJointCheck - crates/bjc-app/src/queue/job.rs
// Calculates one project of the queue in a process of its own.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Started as `boltjointcheck --queue-run`, the program reads the job from
//! its standard input, writes the reports and the result file and ends. A
//! joint that breaks the calculation thus takes neither the window nor the
//! rest of the queue with it.

use std::ffi::OsString;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use bjc_core::project::Project;
use bjc_core::validate::has_errors;
use serde::{Deserialize, Serialize};

use super::kept::{self, Ending, Record, Results};
use super::outcome;
use crate::acceleration::Acceleration;
use crate::author::Author;
use crate::file_messages::{project_error, report_error};
use crate::messages::issue_text;
use crate::report::{self, Meta};
use crate::session::Session;
use crate::{batch, checksum, i18n};

/// Command line flag of one job.
pub const FLAG: &str = "--queue-run";
/// Longest job that is read, in bytes.
const JOB_LIMIT: u64 = 1 << 20;
/// Exit code when the result file cannot be written.
const UNWRITTEN: i32 = 3;

/// The settings of the program that a calculation follows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub language: String,
    pub author: Author,
    pub acceleration: Acceleration,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Job {
    pub project: PathBuf,
    /// The result file; the reports take its name with their extension.
    pub kept: PathBuf,
    /// Extensions of the reports.
    pub reports: Vec<String>,
    /// Longest calculation in seconds.
    pub limit: u64,
    pub settings: Settings,
}

pub fn requested(arguments: &[OsString]) -> bool {
    arguments.iter().any(|word| word == FLAG)
}

/// The report beside a result file.
pub fn report_path(kept: &Path, extension: &str) -> PathBuf {
    kept.with_extension(extension)
}

fn failed(input: String, ending: Ending, detail: String, start: Instant) -> Record {
    Record {
        program: kept::program(),
        input,
        ending,
        detail,
        seconds: start.elapsed().as_secs_f64(),
        reports: Vec::new(),
        results: String::new(),
        tightest: None,
        margins: Vec::new(),
    }
}

/// The kept results of the same input; a run that the time limit cut off
/// is no result to go on with.
fn earlier(job: &Job, input: &str) -> Option<(f64, Results)> {
    let (record, results) = kept::read(&job.kept).ok()?;
    let usable = record.input == input && record.ending != Ending::TimeOver;
    Some((record.seconds, results.filter(|_| usable)?))
}

/// Writes the reports; those that fail leave a line in the record.
fn write_reports(job: &Job, session: &Session, record: &mut Record) {
    for extension in &job.reports {
        let path = report_path(&job.kept, extension);
        match report::write(&path, session, &Meta::now(session)) {
            Ok(()) => record.reports.push(extension.clone()),
            Err(error) => {
                record.detail.push('\n');
                record.detail.push_str(&report_error(&path, &error));
            }
        }
    }
}

fn calculate(job: &Job, start: Instant) -> (Record, Option<Results>) {
    let project = match Project::load(&job.project) {
        Ok(project) => project,
        Err(error) => {
            let detail = project_error(&job.project, &error);
            return (failed(String::new(), Ending::Input, detail, start), None);
        }
    };
    let input = checksum::whole(&project).unwrap_or_default();
    let mut session = Session::default();
    session.author = job.settings.author.clone();
    session.take(project, &job.project);
    let earlier = earlier(job, &input);
    let known = earlier.as_ref().map(|(seconds, _)| *seconds);
    match earlier {
        Some((_, results)) => session.restore(results),
        None => session.confirm(),
    }
    let issues = session.checked().map_or(&[][..], |checked| &checked.issues);
    if has_errors(issues) {
        let texts: Vec<String> = issues.iter().map(issue_text).collect();
        let record = failed(input, Ending::Input, texts.join("\n"), start);
        return (record, None);
    }
    let over = !batch::finished(&mut session, Duration::from_secs(job.limit));
    if over && session.fem.analysis().is_none() {
        let detail = outcome::time_over(job.limit);
        return (failed(input, Ending::TimeOver, detail, start), None);
    }
    let (ending, detail) = outcome::judged(&session);
    let mut record = failed(input, ending, detail, start);
    record.seconds = known.unwrap_or(record.seconds);
    record.margins = outcome::margins(&session);
    record.tightest = outcome::tightest(&record.margins);
    if over {
        record.ending = Ending::TimeOver;
        record.detail = format!("{}\n{}", outcome::backing_missing(), record.detail);
    }
    write_reports(job, &session, &mut record);
    let results = session.fem.outcome().map(|main| Results {
        main: main.clone(),
        backing: session.evidence.backing(),
    });
    (record, results)
}

/// Calculates the project and writes its files.
pub fn run(job: &Job) -> io::Result<Record> {
    let (record, results) = calculate(job, Instant::now());
    kept::write(&job.kept, &record, results.as_ref())?;
    Ok(record)
}

/// Reads the job from the standard input and returns the exit code.
pub fn from_input() -> i32 {
    let mut text = String::new();
    let read = io::stdin().take(JOB_LIMIT).read_to_string(&mut text);
    let job: Job = match read.map(|_| toml::from_str(&text)) {
        Ok(Ok(job)) => job,
        Ok(Err(error)) => {
            eprintln!("{error}");
            return batch::USAGE;
        }
        Err(error) => {
            eprintln!("{error}");
            return batch::USAGE;
        }
    };
    i18n::set(i18n::choose(Some(&job.settings.language)));
    job.settings.acceleration.apply();
    match run(&job) {
        Ok(_) => 0,
        Err(error) => {
            eprintln!("{}: {error}", job.kept.display());
            UNWRITTEN
        }
    }
}
