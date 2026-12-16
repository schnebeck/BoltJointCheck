// l10n: de
// MCalc - crates/mcalc-core/tests/reference/mod.rs
// Comparison of the calculation with a printed example of VDI 2230, rendered for the documentation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every printed value of an example becomes one row with two results of
//! MCalc:
//!
//! - the chain: the whole calculation of the sample project, as the program
//!   runs it, with the deviation it may have;
//! - the step: the equation of MCalc fed with the values the guideline
//!   prints before it, with its roundings and table values. It has to hit
//!   the printed value within one unit of its last printed digit.
//!
//! The rows render as a Markdown table between two marks in the page of
//! the example under docs/validation. The test fails when the page holds
//! another table; with MCALC_BLESS set it writes the table instead.

#![allow(dead_code)]

use std::fs;
use std::path::PathBuf;

const BEGIN: &str = "<!-- table: begin -->";
const END: &str = "<!-- table: end -->";
const PERCENT: f64 = 100.0;

pub struct Row {
    pub step: &'static str,
    pub symbol: &'static str,
    pub unit: &'static str,
    pub printed: f64,
    /// Decimals the guideline prints.
    pub decimals: usize,
    pub chain: f64,
    /// Largest relative deviation of the chain from the printed value.
    pub chain_limit: f64,
    /// The equation with the printed inputs; none where the guideline
    /// reads the value from a chart.
    pub step_value: Option<f64>,
    /// Table of the guideline the printed value comes from; empty for a
    /// value the guideline calculates.
    pub table: &'static str,
}

/// Largest relative deviation of the equation from a value that the
/// guideline reads from one of its tables.
const TABLE_LIMIT: f64 = 1e-2;

/// A row; the deviations follow with `within` and `step`.
pub fn row(step: &'static str, symbol: &'static str, unit: &'static str) -> Row {
    Row {
        step,
        symbol,
        unit,
        printed: f64::NAN,
        decimals: 0,
        chain: f64::NAN,
        chain_limit: 0.0,
        step_value: None,
        table: "",
    }
}

impl Row {
    pub fn printed(mut self, value: f64, decimals: usize) -> Row {
        self.printed = value;
        self.decimals = decimals;
        self
    }

    pub fn chain(mut self, value: f64, limit: f64) -> Row {
        self.chain = value;
        self.chain_limit = limit;
        self
    }

    pub fn step(mut self, value: f64) -> Row {
        self.step_value = Some(value);
        self
    }

    /// The printed value is read from the table `table`.
    pub fn table(mut self, table: &'static str) -> Row {
        self.table = table;
        self
    }

    /// Largest deviation of the equation: one unit of the last printed
    /// digit, or TABLE_LIMIT of a table value.
    fn step_limit(&self) -> f64 {
        if self.table.is_empty() {
            10f64.powi(-(self.decimals as i32)) * (1.0 + 1e-9)
        } else {
            TABLE_LIMIT * self.printed.abs()
        }
    }

    fn chain_deviation(&self) -> f64 {
        (self.chain - self.printed) / self.printed.abs()
    }
}

/// Every chain within its limit, every step within one unit of the last
/// printed digit.
pub fn check(rows: &[Row]) {
    for row in rows {
        let deviation = row.chain_deviation();
        assert!(
            deviation.abs() <= row.chain_limit,
            "{} {}: chain {} against {} ({:+.3} %)",
            row.step,
            row.symbol,
            row.chain,
            row.printed,
            deviation * PERCENT
        );
        if let Some(value) = row.step_value {
            assert!(
                (value - row.printed).abs() <= row.step_limit(),
                "{} {}: step {} against {}",
                row.step,
                row.symbol,
                value,
                row.printed
            );
        }
    }
}

/// The number with a decimal comma and a true minus sign.
fn number(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}").replace('.', ",");
    match text.strip_prefix('-') {
        Some(rest) => format!("−{rest}"),
        None => text,
    }
}

fn percent(value: f64) -> String {
    let text = number(value * PERCENT, 2);
    if value >= 0.0 {
        format!("+{text} %")
    } else {
        format!("{text} %")
    }
}

/// The rows as a Markdown table.
pub fn render(rows: &[Row]) -> String {
    let mut text = String::from(
        "| Schritt | Größe | Einheit | Richtlinie | MCalc | Abweichung | Gleichung mit den Werten der Richtlinie |\n\
         | --- | --- | --- | ---: | ---: | ---: | ---: |\n",
    );
    for row in rows {
        let finer = row.decimals + 2;
        let step = row
            .step_value
            .map_or_else(|| String::from("–"), |value| number(value, finer));
        let printed = match row.table {
            "" => number(row.printed, row.decimals),
            table => format!("{} ({table})", number(row.printed, row.decimals)),
        };
        text.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            row.step,
            row.symbol,
            row.unit,
            printed,
            number(row.chain, finer),
            percent(row.chain_deviation()),
            step
        ));
    }
    text
}

fn page(name: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    root.join("../../docs/validation").join(name)
}

/// The table of the page `name` agrees with the rows, or is written with
/// MCALC_BLESS set.
pub fn agree(name: &str, rows: &[Row]) {
    let path = page(name);
    let text = fs::read_to_string(&path).expect("page of the example");
    let start = text.find(BEGIN).expect("begin mark") + BEGIN.len();
    let end = text.find(END).expect("end mark");
    let table = format!("\n{}", render(rows));
    if std::env::var_os("MCALC_BLESS").is_some() {
        let written = format!("{}{table}{}", &text[..start], &text[end..]);
        fs::write(&path, written).expect("page written");
        return;
    }
    assert_eq!(
        text[start..end],
        table,
        "table of {name}; MCALC_BLESS=1 writes it"
    );
}
