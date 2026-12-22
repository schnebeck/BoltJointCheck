// BoltJointCheck - crates/bjc-app/src/report/content.rs
// Content of the report as blocks, taken from the confirmed session.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::calc::CalcKind;
use bjc_core::model::Joint;
use bjc_core::table::{Cell, ResultTable};
use chrono::Local;

use super::assumptions;
use super::backing;
use super::cover::{self, Field, Signature};
use super::fem;
use super::inputs;
use super::pictures::Picture;
use super::sketch::{self, Sketch};
use crate::basis;
use crate::i18n::{fill, tr};
use crate::issue_groups::grouped;
use crate::joint_diagram::{self, Drawing};
use crate::messages::failure_text;
use crate::session::{CalcRun, Session};
use crate::texts::{cell_text, column_head, table_title};
use crate::verdict::Verdict;

/// Facts about the report that the session does not hold.
pub struct Meta {
    /// Name of the project file, if the input is saved.
    pub file: Option<String>,
    /// Date and time of the report as printed.
    pub date: String,
}

impl Meta {
    /// The facts for a report of this moment.
    pub fn now(session: &Session) -> Meta {
        Meta {
            file: session.file_name(),
            date: Local::now().format(tr("format.date")).to_string(),
        }
    }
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
    /// Pictures side by side.
    Pictures(Vec<Picture>),
    Sketch(Sketch),
    Diagram(Drawing),
    /// The overall verdict in a frame.
    Verdict(Verdict),
    /// The title block of the first page.
    Fields(Vec<Field>),
    /// One point of a list.
    Point(String),
    Signatures(Vec<Signature>),
    /// Ends the first page, unless its blocks already run on to the next.
    PageBreak,
}

pub(super) fn result_table(table: &ResultTable) -> TextTable {
    let is_number = |index: usize| {
        let cell = |row: &Vec<Cell>| {
            let cell = &row[index];
            matches!(cell, Cell::Number(_) | Cell::AtLeast(_) | Cell::AtMost(_))
        };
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

fn run(blocks: &mut Vec<Block>, joint: &Joint, run: &CalcRun) {
    blocks.push(Block::Heading(tr(run.kind.key()).to_string()));
    match &run.outcome {
        Err(error) => blocks.push(Block::Text(failure_text(*error).to_string())),
        Ok(tables) => {
            // The other calculations have their basis in its own chapter.
            if run.kind == CalcKind::BeddedBeam {
                let basis = basis::taken(run.kind, joint).into_iter();
                blocks.extend(basis.map(|text| Block::Text(text.to_string())));
            }
            blocks.extend(tables.iter().map(|table| Block::Table(result_table(table))));
            let drawings = run.diagrams.iter().filter_map(joint_diagram::drawing);
            blocks.extend(drawings.map(Block::Diagram));
            let note = crate::messages::thread_span_note(tables);
            blocks.extend(note.map(|text| Block::Text(text.to_string())));
            blocks.extend(crate::bedded_note::note(tables).map(Block::Text));
        }
    }
}

/// Blocks of the report, or nothing while the input is not confirmed.
pub fn blocks(session: &Session, meta: &Meta) -> Option<Vec<Block>> {
    let checked = session.checked().filter(|checked| checked.is_confirmed())?;
    let mut blocks = cover::blocks(session, checked, meta);
    blocks.extend(backing::blocks(session, checked));
    blocks.extend(assumptions::blocks(session, checked));
    blocks.push(Block::Heading(tr("report.inputs").to_string()));
    blocks.extend(sketch::top_view(&session.joint).map(Block::Sketch));
    blocks.extend(inputs::tables(&session.joint).into_iter().map(Block::Table));
    blocks.push(Block::Heading(tr("check.title").to_string()));
    if checked.issues.is_empty() {
        blocks.push(Block::Text(tr("check.clean").to_string()));
    }
    for group in grouped(&checked.issues) {
        let text = fill("check.finding", &[tr("check.warning"), &group.text()]);
        blocks.push(Block::Text(text));
    }
    blocks.extend(fem::blocks(session));
    for item in &checked.runs {
        run(&mut blocks, &session.joint, item);
    }
    Some(blocks)
}
