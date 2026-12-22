// BoltJointCheck - crates/bjc-app/src/queue/overview.rs
// The table of all projects of the queue as a file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io;
use std::path::Path;

use bjc_core::replace_file::replace_file;

use super::{words, Queue};
use crate::i18n::tr;
use crate::report::csv;
use crate::report::TextTable;

const HEAD: [&str; 7] = [
    "queue.project",
    "queue.method",
    "queue.result",
    "queue.tightest",
    "col.reserve",
    "queue.time",
    "queue.detail",
];

/// One line for every project, those that need attention first.
pub fn table(queue: &Queue) -> TextTable {
    let entries = queue
        .order()
        .into_iter()
        .map(|index| &queue.entries()[index]);
    let rows = entries.map(|entry| {
        let record = entry.valid();
        let [check, reserve] = words::tightest(record);
        vec![
            entry.listed.name.clone(),
            words::method(entry).to_string(),
            words::standing(entry.standing()).to_string(),
            check,
            reserve,
            words::time(record),
            words::detail(entry)
                .unwrap_or_default()
                .replace('\n', " | "),
        ]
    });
    TextTable {
        caption: tr("queue.title").to_string(),
        head: HEAD.iter().map(|key| tr(key).to_string()).collect(),
        numeric: vec![false; HEAD.len()],
        rows: rows.collect(),
    }
}

pub fn write(queue: &Queue, path: &Path) -> io::Result<()> {
    replace_file(path, csv::single(&table(queue)).as_bytes())
}
