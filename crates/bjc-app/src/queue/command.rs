// BoltJointCheck - crates/bjc-app/src/queue/command.rs
// Calculates all projects of a folder without a window.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! `boltjointcheck --batch folder` calculates every project of the folder
//! that has no valid result yet. Reports, result files and the overview go
//! into the folder of the results, where the window finds them as well.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use super::entry::{Entry, Standing};
use super::job::Settings;
use super::kept::Ending;
use super::plan::{projects_in, Plan};
use super::{overview, words, Queue};
use crate::batch::{FULFILLED, LIMIT_FLAG, NOT_FULFILLED, NO_REPORT, USAGE};
use crate::i18n::{self, fill, tr};
use crate::markup;
use crate::report::csv;

pub const FLAG: &str = "--batch";
const USAGE_TEXT: &str = "usage: boltjointcheck --batch <folder> [--limit <seconds per project>]";
const POLL_INTERVAL: Duration = Duration::from_millis(200);

pub fn requested(arguments: &[OsString]) -> bool {
    arguments.iter().any(|word| word == FLAG)
}

/// The folder and the longest time per project in seconds.
pub fn read(arguments: &[OsString]) -> Option<(PathBuf, u64)> {
    let mut folders = Vec::new();
    let mut limit = Plan::default().limit;
    let mut words = arguments.iter().skip(1);
    while let Some(word) = words.next() {
        if word == LIMIT_FLAG {
            limit = words.next()?.to_str()?.parse().ok()?;
        } else if word != FLAG {
            folders.push(PathBuf::from(word));
        }
    }
    let [folder] = <[PathBuf; 1]>::try_from(folders).ok()?;
    Some((folder, limit))
}

/// The project with its result in one line.
fn line(entry: &Entry) -> String {
    let record = entry.valid();
    let [check, reserve] = words::tightest(record);
    let parts = [
        words::standing(entry.standing()).to_string(),
        format!("{} {reserve}", markup::written(&check))
            .trim()
            .to_string(),
        words::time(record),
    ];
    let filled = parts.into_iter().filter(|part| !part.is_empty());
    let result: Vec<String> = filled.collect();
    format!("{}: {}", entry.listed.name, result.join(", "))
}

/// Calculates until nothing is open; tells every project once it is done.
fn work(queue: &mut Queue, program: &Path) {
    let settings = Settings {
        language: i18n::current().to_string(),
        ..Settings::default()
    };
    let mut told = vec![false; queue.entries().len()];
    let mut tell = |queue: &Queue, all: bool| {
        let open = queue.open();
        for (index, entry) in queue.entries().iter().enumerate() {
            let rests = matches!(queue.status(entry), super::Status::Resting(_));
            if !told[index] && rests && (all || !open.contains(&index)) {
                told[index] = true;
                println!("{}", line(entry));
            }
        }
    };
    queue.start(program, settings);
    while queue.is_running() {
        thread::sleep(POLL_INTERVAL);
        if queue.poll(program) {
            tell(queue, false);
        }
    }
    tell(queue, true);
}

/// Runs the folder with `program` and returns the exit code.
pub fn run(program: &Path, folder: &Path, limit: u64) -> i32 {
    let projects = match projects_in(folder) {
        Ok(projects) => projects,
        Err(error) => {
            eprintln!("{}: {error}", folder.display());
            return NO_REPORT;
        }
    };
    if projects.is_empty() {
        eprintln!(
            "{}",
            fill("queue.no_projects", &[&folder.display().to_string()])
        );
        return NO_REPORT;
    }
    let mut queue = Queue::new(Plan {
        limit,
        ..Plan::default()
    });
    queue.add(&projects);
    work(&mut queue, program);
    if let Some(message) = &queue.message {
        eprintln!("{message}");
    }
    println!("{}", words::summary(&queue));
    let file = format!("{}.{}", tr("queue.overview"), csv::EXTENSION);
    let path = queue.folder().join(file);
    if let Err(error) = overview::write(&queue, &path) {
        eprintln!("{}: {error}", path.display());
        return NO_REPORT;
    }
    println!("{}", path.display());
    let passed = |entry: &Entry| entry.standing() == Standing::Done(Ending::Fulfilled);
    match queue.entries().iter().all(passed) {
        true => FULFILLED,
        false => NOT_FULFILLED,
    }
}

/// Runs what the arguments ask for and returns the exit code.
pub fn from_arguments(arguments: &[OsString]) -> i32 {
    let (Some((folder, limit)), Ok(program)) = (read(arguments), std::env::current_exe()) else {
        eprintln!("{USAGE_TEXT}");
        return USAGE;
    };
    run(&program, &folder, limit)
}
