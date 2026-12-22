// BoltJointCheck - crates/bjc-app/src/series/kept.rs
// The curve of a series from the results of the queue.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::curve::{Curve, Point, Share, Verdict};
use super::projects::Member;
use crate::queue::entry::{Entry, Standing};
use crate::queue::kept::Ending;
use crate::queue::{words, Queue};

fn verdict(entry: &Entry, shares: &[Share]) -> Verdict {
    match entry.standing() {
        Standing::Done(Ending::Fulfilled) => Verdict::Fulfilled,
        Standing::Done(Ending::Failed) => Verdict::Failed,
        Standing::Done(Ending::Judgement) => Verdict::Judgement,
        // The result stands, the runs that back it up do not.
        Standing::Done(Ending::TimeOver) if !shares.is_empty() => Verdict::Judgement,
        _ => Verdict::Missing,
    }
}

fn point(entry: &Entry, member: &Member) -> Point {
    let margins = entry.valid().map_or(&[][..], |record| &record.margins);
    let share = |own: &crate::queue::kept::Tightest| Share {
        check: own.check.clone(),
        reserve: own.reserve,
    };
    let shares: Vec<Share> = margins.iter().map(share).collect();
    Point {
        value: member.value,
        verdict: verdict(entry, &shares),
        note: words::standing(entry.standing()).to_string(),
        shares,
    }
}

/// The projects of the series that the entry `index` belongs to, in
/// ascending order of the changed value.
pub fn places(queue: &Queue, index: usize) -> Vec<usize> {
    let member = |index: usize| queue.entries()[index].listed.member.as_ref();
    let Some(own) = member(index) else {
        return Vec::new();
    };
    let same = |index: &usize| member(*index).is_some_and(|other| other.series == own.series);
    let mut found: Vec<usize> = (0..queue.entries().len()).filter(same).collect();
    let value = |index: usize| member(index).map_or(0.0, |own| own.value);
    found.sort_by(|a, b| value(*a).total_cmp(&value(*b)));
    found
}

/// The curve of the projects at `places`, which belong to one series.
pub fn curve(queue: &Queue, places: &[usize]) -> Option<Curve> {
    let entries = places.iter().map(|&index| &queue.entries()[index]);
    let members = entries.filter_map(|entry| Some((entry, entry.listed.member.as_ref()?)));
    let (_, first) = members.clone().next()?;
    Some(Curve {
        title: first.title.clone(),
        unit: first.unit.clone(),
        present: first.present,
        points: members.map(|(entry, own)| point(entry, own)).collect(),
    })
}
