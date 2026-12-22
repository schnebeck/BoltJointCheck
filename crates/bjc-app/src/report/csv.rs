// BoltJointCheck - crates/bjc-app/src/report/csv.rs
// Tables of the report as comma-separated values for a spreadsheet.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The file holds the tables of the PDF report in the same order, each
//! under its title and followed by an empty line. Fields are separated as a
//! spreadsheet of the language expects it: by a semicolon where the comma
//! is the decimal mark, by a comma otherwise. A byte order mark names the
//! file as UTF-8.

use std::path::Path;

use super::content::{Block, TextTable};
use crate::i18n::tr;
use crate::markup;

pub const EXTENSION: &str = "csv";

const BYTE_ORDER_MARK: char = '\u{feff}';
const MINUS_SIGN: char = '\u{2212}';
const LINE_END: &str = "\r\n";

/// Whether the path names a file of comma-separated values.
pub fn is_named(path: &Path) -> bool {
    let extension = path.extension().and_then(|found| found.to_str());
    extension.is_some_and(|found| found.eq_ignore_ascii_case(EXTENSION))
}

fn separator() -> char {
    if tr("format.decimal") == "," {
        ';'
    } else {
        ','
    }
}

/// The text of a cell, with symbols such as F_Mzul as they are written. A
/// minus sign before a digit becomes the character that a spreadsheet reads
/// as a sign.
fn plain(text: &str) -> String {
    let written = markup::written(text);
    let mut characters = written.chars().peekable();
    let mut found = String::new();
    while let Some(character) = characters.next() {
        let signs = character == MINUS_SIGN;
        let number = characters.peek().is_some_and(char::is_ascii_digit);
        found.push(if signs && number { '-' } else { character });
    }
    found
}

fn field(text: &str, separator: char) -> String {
    let text = plain(text);
    let special = [separator, '"', '\n', '\r'];
    if text.contains(special) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

fn line(cells: &[String], separator: char) -> String {
    let fields: Vec<String> = cells.iter().map(|cell| field(cell, separator)).collect();
    let mut found = fields.join(&separator.to_string());
    found.push_str(LINE_END);
    found
}

fn table(table: &TextTable, heading: &str, separator: char) -> String {
    let title = if table.caption.is_empty() {
        heading
    } else {
        &table.caption
    };
    let mut found = line(&[title.to_string()], separator);
    found.push_str(&line(&table.head, separator));
    for row in &table.rows {
        found.push_str(&line(row, separator));
    }
    found.push_str(LINE_END);
    found
}

/// One table as a file of its own.
pub(crate) fn single(content: &TextTable) -> String {
    format!("{BYTE_ORDER_MARK}{}", table(content, "", separator()))
}

/// The title block of the report and all its tables.
pub fn text(blocks: &[Block]) -> String {
    let separator = separator();
    let mut found = String::from(BYTE_ORDER_MARK);
    let mut heading = "";
    for block in blocks {
        match block {
            Block::Heading(text) => heading = text,
            Block::Fields(fields) => {
                for entry in fields {
                    let cells = [entry.label.clone(), entry.value.clone()];
                    found.push_str(&line(&cells, separator));
                }
                found.push_str(LINE_END);
            }
            Block::Verdict(verdict) => {
                found.push_str(&line(std::slice::from_ref(&verdict.headline), separator));
                found.push_str(LINE_END);
            }
            Block::Table(content) => found.push_str(&table(content, heading, separator)),
            _ => {}
        }
    }
    found
}
