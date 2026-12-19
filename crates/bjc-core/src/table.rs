// BoltJointCheck - crates/bjc-core/src/table.rs
// Result tables: the common output format of every calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// Text shown as it is: names, symbols of units, steps of a standard.
    Text(String),
    /// Text named by its key in the localization file.
    Label(&'static str),
    Number(f64),
    /// Smallest value that a check allows.
    AtLeast(f64),
    /// Largest value that a check allows.
    AtMost(f64),
}

impl Cell {
    pub fn text(value: &str) -> Cell {
        Cell::Text(value.to_string())
    }
}

/// Column head. `key` names the heading text in the localization file.
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub key: &'static str,
    /// Unit of the numbers in this column; empty for text columns.
    pub unit: &'static str,
    pub decimals: usize,
}

impl Column {
    pub fn text(key: &'static str) -> Column {
        Column {
            key,
            unit: "",
            decimals: 0,
        }
    }

    pub fn number(key: &'static str, unit: &'static str, decimals: usize) -> Column {
        Column {
            key,
            unit,
            decimals,
        }
    }
}

/// One table of results. `title` names the title text in the localization
/// file; `subject` names the part of the joint the table holds for and is
/// empty for a table of the whole joint.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultTable {
    pub title: &'static str,
    pub subject: String,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Cell>>,
}

impl ResultTable {
    /// The table as the result for `subject`.
    pub fn about(mut self, subject: &str) -> ResultTable {
        self.subject = subject.to_string();
        self
    }
}
