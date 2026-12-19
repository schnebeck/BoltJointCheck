// BoltJointCheck - crates/bjc-app/src/report/content.rs
// Content of the report as blocks, taken from the confirmed session.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::table::{Cell, ResultTable};

use super::fem;
use super::inputs;
use super::sketch::{self, Sketch};
use crate::i18n::{fill, tr};
use crate::markup;
use crate::messages::{failure_text, issue_text};
use crate::session::{CalcRun, Session};
use crate::texts::{cell_text, column_head, table_title};
use crate::verdict::{self, Verdict};

/// Facts about the report that the session does not hold.
pub struct Meta {
    /// Name of the project file, if the input is saved.
    pub file: Option<String>,
    /// Date and time of the report as printed.
    pub date: String,
}

pub struct TextTable {
    pub caption: String,
    pub head: Vec<String>,
    /// Columns of numbers are set flush right.
    pub numeric: Vec<bool>,
    pub rows: Vec<Vec<String>>,
}

pub enum Block {
    Title(String),
    Heading(String),
    Text(String),
    Table(TextTable),
    Sketch(Sketch),
    /// The overall verdict in a frame.
    Verdict(Verdict),
}

pub(super) fn result_table(table: &ResultTable) -> TextTable {
    let is_number = |index: usize| {
        let cell = |row: &Vec<Cell>| matches!(row[index], Cell::Number(_));
        table.rows.iter().any(cell)
    };
    let row_texts = |row: &Vec<Cell>| {
        let cells = row.iter().zip(&table.columns);
        cells
            .map(|(cell, column)| cell_text(cell, column.decimals))
            .collect()
    };
    TextTable {
        caption: table_title(table),
        head: table.columns.iter().map(column_head).collect(),
        numeric: (0..table.columns.len()).map(is_number).collect(),
        rows: table.rows.iter().map(row_texts).collect(),
    }
}

fn run(blocks: &mut Vec<Block>, run: &CalcRun) {
    blocks.push(Block::Heading(tr(run.kind.key()).to_string()));
    match &run.outcome {
        Err(error) => blocks.push(Block::Text(failure_text(*error).to_string())),
        Ok(tables) => {
            blocks.push(Block::Text(tr(run.kind.basis_key()).to_string()));
            blocks.extend(tables.iter().map(|table| Block::Table(result_table(table))));
            let note = crate::messages::thread_span_note(tables);
            blocks.extend(note.map(|text| Block::Text(text.to_string())));
        }
    }
}

/// Blocks of the report, or nothing while the input is not confirmed.
pub fn blocks(session: &Session, meta: &Meta) -> Option<Vec<Block>> {
    let checked = session.checked().filter(|checked| checked.is_confirmed())?;
    let unsaved = || tr("report.unsaved").to_string();
    let file = meta.file.as_deref().map_or_else(unsaved, markup::literal);
    let mut blocks = vec![
        Block::Title(tr("report.title").to_string()),
        Block::Text(fill("report.file", &[&file])),
        Block::Text(fill("report.date", &[&meta.date])),
    ];
    blocks.extend(verdict::of(session, checked).map(Block::Verdict));
    blocks.push(Block::Heading(tr("report.inputs").to_string()));
    blocks.extend(sketch::top_view(&session.joint).map(Block::Sketch));
    blocks.extend(inputs::tables(&session.joint).into_iter().map(Block::Table));
    blocks.push(Block::Heading(tr("check.title").to_string()));
    if checked.issues.is_empty() {
        blocks.push(Block::Text(tr("check.clean").to_string()));
    }
    for issue in &checked.issues {
        let text = fill("check.finding", &[tr("check.warning"), &issue_text(issue)]);
        blocks.push(Block::Text(text));
    }
    blocks.extend(fem::blocks(session));
    for item in &checked.runs {
        run(&mut blocks, item);
    }
    Some(blocks)
}
