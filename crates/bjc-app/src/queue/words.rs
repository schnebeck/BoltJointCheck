// BoltJointCheck - crates/bjc-app/src/queue/words.rs
// The projects of the queue and their results in words.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use bjc_core::fem::MeshLevel;

use super::entry::{Entry, Method, Standing};
use super::kept::{Ending, Record};
use super::{Queue, Status};
use crate::i18n::{fill, tr};
use crate::report::margins;

const SECONDS_PER_MINUTE: u64 = 60;

pub fn method(entry: &Entry) -> &'static str {
    match entry.look.method {
        None => tr("report.no_control"),
        Some(Method::Model) => tr("queue.method_model"),
        Some(Method::Elements(_)) if entry.look.both_meshes => tr("queue.method_both"),
        Some(Method::Elements(MeshLevel::Coarse)) => tr("queue.method_coarse"),
        Some(Method::Elements(MeshLevel::Fine)) => tr("queue.method_fine"),
    }
}

pub fn ending(ending: Ending) -> &'static str {
    match ending {
        Ending::Fulfilled => tr("queue.fulfilled"),
        Ending::Judgement => tr("queue.judgement"),
        Ending::Failed => tr("queue.failed"),
        Ending::Input => tr("queue.fault"),
        Ending::NoResult => tr("queue.no_result"),
        Ending::TimeOver => tr("queue.over"),
        Ending::Broken => tr("queue.crashed"),
    }
}

pub fn standing(standing: Standing) -> &'static str {
    match standing {
        Standing::Fault => tr("queue.fault"),
        Standing::Open => tr("queue.ready"),
        Standing::Stale => tr("queue.stale"),
        Standing::Done(how) => ending(how),
    }
}

/// Minutes from the first full one on, seconds below.
pub fn duration(time: Duration) -> String {
    if time < Duration::from_secs(1) {
        return fill("queue.seconds", &["< 1"]);
    }
    let seconds = time.as_secs_f64().round() as u64;
    if seconds < SECONDS_PER_MINUTE {
        return fill("queue.seconds", &[&seconds.to_string()]);
    }
    let minutes = (seconds + SECONDS_PER_MINUTE / 2) / SECONDS_PER_MINUTE;
    fill("queue.minutes", &[&minutes.to_string()])
}

pub fn status(status: Status) -> String {
    match status {
        Status::Running(since) => fill("queue.running", &[&duration(since)]),
        Status::Waiting => tr("queue.waiting").to_string(),
        Status::Resting(rest) => standing(rest).to_string(),
    }
}

/// What the program knows beyond the status: the verdict, the errors of the
/// input or why the result does not count.
pub fn detail(entry: &Entry) -> Option<String> {
    match entry.standing() {
        Standing::Fault => entry.look.fault.clone(),
        Standing::Open => None,
        Standing::Stale => Some(tr("queue.stale_hint").to_string()),
        Standing::Done(_) => entry.valid().map(|record| record.detail.clone()),
    }
}

/// The check with the smallest reserve, and that reserve.
pub fn tightest(record: Option<&Record>) -> [String; 2] {
    match record.and_then(|record| record.tightest.as_ref()) {
        Some(tight) => [tight.check.clone(), margins::text(Some(tight.reserve))],
        None => [String::new(), String::new()],
    }
}

/// The time that the calculation of the valid record took.
pub fn time(record: Option<&Record>) -> String {
    let seconds = record.map(|record| Duration::from_secs_f64(record.seconds.max(0.0)));
    seconds.map(duration).unwrap_or_default()
}

/// The counts of all projects in one line; what no project has stays out.
pub fn summary(queue: &Queue) -> String {
    let standings: Vec<Standing> = queue.entries().iter().map(Entry::standing).collect();
    let mut parts = Vec::new();
    let mut count = |key: &'static str, test: &dyn Fn(Standing) -> bool| {
        let found = standings.iter().filter(|one| test(**one)).count();
        if found > 0 {
            parts.push(fill(key, &[&found.to_string()]));
        }
    };
    let done = |how: Ending| move |one: Standing| one == Standing::Done(how);
    count("queue.count_failed", &done(Ending::Failed));
    count("queue.count_none", &|one| {
        use Ending::{Broken, Input, NoResult, TimeOver};
        matches!(one, Standing::Done(Input | NoResult | TimeOver | Broken))
    });
    count("queue.count_fault", &|one| one == Standing::Fault);
    count("queue.count_judgement", &done(Ending::Judgement));
    count("queue.count_fulfilled", &done(Ending::Fulfilled));
    count("queue.count_open", &|one| {
        matches!(one, Standing::Open | Standing::Stale)
    });
    let total = fill("queue.count", &[&standings.len().to_string()]);
    format!("{total} {}", parts.join(" \u{b7} "))
}
