// BoltJointCheck - crates/bjc-app/src/report/cover.rs
// First page of the report: what was calculated, the safeties, the assembly, the signatures.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::table::{Cell, ResultTable};

use super::card;
use super::content::{Block, Meta, TextTable};
use crate::i18n::{fill, tr};
use crate::markup;
use crate::session::{Checked, Session};
use crate::texts::{cell_text, format_number};
use crate::verdict::{self, Outcome, FAILED, FULFILLED, WARNED};
use crate::verified;

/// Places of the cells in a row of the table of the checks.
const STEP: usize = 0;
const QUANTITY: usize = 1;
const VALUE: usize = 2;
const REQUIRED: usize = 3;
const UNIT: usize = 4;
const RESULT: usize = 5;
const BOLT: usize = 6;
const PERCENT: f64 = 100.0;

/// One entry of the title block; an empty value leaves room for handwriting.
pub struct Field {
    pub label: String,
    pub value: String,
    /// Takes the whole width of the page.
    pub wide: bool,
}

/// One line for a signature with the name that is known.
pub struct Signature {
    pub role: String,
    pub name: String,
}

fn field(key: &'static str, value: &str) -> Field {
    Field {
        label: tr(key).to_string(),
        value: markup::literal(value.trim()),
        wide: false,
    }
}

fn fields(session: &Session, meta: &Meta) -> Vec<Field> {
    let document = &session.document;
    let file = meta.file.as_deref();
    let mut found = vec![
        field("document.project", &document.project),
        field("document.drawing", &document.drawing),
        field("document.part", &document.part),
        field("document.revision", &document.revision),
        field("report.company", &session.author.office()),
        field("report.file", file.unwrap_or(tr("report.unsaved"))),
        field("report.program_field", &super::program()),
        field("report.date", &meta.date),
    ];
    found.push(Field {
        wide: true,
        ..field("report.rules", tr("report.rules_text"))
    });
    found
}

fn has_verdict(row: &[Cell]) -> bool {
    [FULFILLED, FAILED, WARNED]
        .map(Cell::Label)
        .contains(&row[RESULT])
}

/// The value with the unit behind it, where it has one.
fn with_unit(value: &Cell, unit: &Cell) -> String {
    let text = cell_text(value, 3);
    match cell_text(unit, 0).as_str() {
        "" => text,
        unit => format!("{text} {unit}"),
    }
}

/// Every check with its value, the required one and the bolt that decides.
fn safeties(tables: &[ResultTable]) -> TextTable {
    let several = tables.len() > 1;
    let mut head = vec![
        tr("col.step").to_string(),
        tr("col.quantity").to_string(),
        tr("col.value").to_string(),
        tr("col.required").to_string(),
        tr("col.governing").to_string(),
        tr("col.result").to_string(),
    ];
    let mut numeric = vec![false, false, true, true, false, false];
    if several {
        head.insert(0, tr("input.fastener").to_string());
        numeric.insert(0, false);
    }
    let mut rows = Vec::new();
    for table in tables {
        for row in table.rows.iter().filter(|row| has_verdict(row)) {
            let mut cells = vec![
                cell_text(&row[STEP], 0),
                cell_text(&row[QUANTITY], 0),
                with_unit(&row[VALUE], &row[UNIT]),
                cell_text(&row[REQUIRED], 0),
                cell_text(&row[BOLT], 0),
                cell_text(&row[RESULT], 0),
            ];
            if several {
                cells.insert(0, markup::literal(&table.subject));
            }
            rows.push(cells);
        }
    }
    TextTable {
        caption: String::new(),
        head,
        numeric,
        rows,
    }
}

/// How far the value stands from the required one, as a share of it.
fn reserve(row: &[Cell]) -> Option<f64> {
    match (&row[VALUE], &row[REQUIRED]) {
        (Cell::Number(value), Cell::AtLeast(least)) if *least > 0.0 => Some(value / least - 1.0),
        (Cell::Number(value), Cell::AtMost(most)) if *value > 0.0 => Some(most / value - 1.0),
        _ => None,
    }
}

/// The check with the smallest reserve in one sentence.
fn tightest(tables: &[ResultTable]) -> Option<String> {
    let rows = tables.iter().flat_map(|table| &table.rows);
    let reserves = rows
        .filter(|row| has_verdict(row))
        .filter_map(|row| reserve(row).map(|share| (row, share)));
    let (row, share) = reserves.min_by(|a, b| a.1.total_cmp(&b.1))?;
    let percent = format_number(share * PERCENT, 1);
    let name = [cell_text(&row[STEP], 0), cell_text(&row[QUANTITY], 0)];
    Some(fill("report.tightest", &[&name[0], &name[1], &percent]))
}

/// Steps that have no value to check, each with its reason.
fn unchecked(tables: &[ResultTable]) -> Vec<String> {
    let mut found = Vec::new();
    for row in tables.iter().flat_map(|table| &table.rows) {
        let reason = matches!(&row[VALUE], Cell::Label(key) if key.starts_with(verdict::SECTION));
        if !reason || has_verdict(row) || row[RESULT] != Cell::text("") {
            continue;
        }
        let parts = [STEP, QUANTITY, VALUE].map(|index| cell_text(&row[index], 0));
        let line = fill("report.unchecked", &[&parts[0], &parts[1], &parts[2]]);
        if !found.contains(&line) {
            found.push(line);
        }
    }
    found
}

fn signatures(session: &Session) -> Vec<Signature> {
    let line = |key: &'static str, name: &str| Signature {
        role: tr(key).to_string(),
        name: markup::literal(name.trim()),
    };
    vec![
        line("report.made_by", &session.author.name),
        line("report.checked_by", &session.document.checker),
    ]
}

pub(super) fn blocks(session: &Session, checked: &Checked, meta: &Meta) -> Vec<Block> {
    let mut blocks = vec![
        Block::Title(tr("report.title").to_string()),
        Block::Fields(fields(session, meta)),
    ];
    let found = verdict::of(session, checked);
    let passed = found
        .as_ref()
        .is_some_and(|found| found.outcome == Outcome::Passed);
    blocks.extend(found.map(Block::Verdict));
    let tables = verified::check_tables(session, checked);
    if tables.is_empty() {
        blocks.push(Block::Text(tr("report.no_checks").to_string()));
    } else {
        blocks.push(Block::Heading(tr("report.safeties").to_string()));
        blocks.push(Block::Table(safeties(&tables)));
        let sentence = tightest(&tables).filter(|_| passed);
        blocks.extend(sentence.map(Block::Text));
        blocks.extend(unchecked(&tables).into_iter().map(Block::Text));
    }
    if !checked.issues.is_empty() {
        let count = checked.issues.len().to_string();
        blocks.push(Block::Text(fill("report.findings", &[&count])));
    }
    blocks.extend(card::blocks(session));
    blocks.push(Block::Signatures(signatures(session)));
    blocks.push(Block::PageBreak);
    blocks
}
