// BoltJointCheck - crates/bjc-app/src/queue/outcome.rs
// What the queue notes about a calculated project.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::kept::{Ending, Tightest};
use crate::fem_messages::failure_text;
use crate::fem_run::{Failure, State};
use crate::i18n::{fill, tr};
use crate::markup;
use crate::report::{margins, safeties};
use crate::session::Session;
use crate::verdict::{self, Outcome};
use crate::verified::check_tables;

const SECONDS_PER_MINUTE: u64 = 60;

pub fn time_over(seconds: u64) -> String {
    let minutes = seconds.div_ceil(SECONDS_PER_MINUTE).to_string();
    fill("queue.time_over", &[&minutes])
}

/// The result is there, the runs that back it up are not.
pub fn backing_missing() -> String {
    tr("queue.backing_missing").to_string()
}

/// How the calculation of the session ended and the verdict in words.
pub fn judged(session: &Session) -> (Ending, String) {
    if let State::Done(Err(failure)) = session.fem.state() {
        let ending = match failure {
            Failure::Worker => Ending::Broken,
            Failure::Input => Ending::Input,
            Failure::Finding(_) => Ending::NoResult,
        };
        return (ending, failure_text(failure));
    }
    let checked = session.checked();
    let Some(found) = checked.and_then(|checked| verdict::of(session, checked)) else {
        return (Ending::Judgement, tr("queue.no_checks").to_string());
    };
    let ending = match found.outcome {
        Outcome::Passed => Ending::Fulfilled,
        Outcome::Warned | Outcome::Pending => Ending::Judgement,
        Outcome::Failed => Ending::Failed,
    };
    let mut lines = vec![found.headline];
    lines.extend(found.lines);
    (ending, markup::written(&lines.join("\n")))
}

/// The check with the smallest reserve: its step, its quantity and in a
/// joint of several types the type.
pub fn tightest(session: &Session) -> Option<Tightest> {
    let checked = session.checked()?;
    let tables = check_tables(session, checked);
    if tables.is_empty() {
        return None;
    }
    let (_, found) = safeties::table(session, checked, &tables);
    let (tight, reserve) = margins::tightest(&found)?;
    let mut check = format!("{} {}", tight.step, tight.quantity);
    if !tight.subject.is_empty() {
        check = format!("{check} ({})", tight.subject);
    }
    Some(Tightest { check, reserve })
}
