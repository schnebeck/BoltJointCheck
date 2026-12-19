// BoltJointCheck - crates/bjc-app/src/report/safeties.rs
// Table of the verified safeties on the first page of the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::coverage::limits;
use bjc_core::fastener::Fastener;
use bjc_core::table::{Cell, ResultTable};

use super::content::TextTable;
use crate::i18n::{fill, tr};
use crate::markup;
use crate::session::{Checked, Session};
use crate::standing;
use crate::texts::{cell_text, format_number};
use crate::verdict::{self, FAILED, FULFILLED, WARNED};

/// Places of the cells in a row of the table of the checks.
const STEP: usize = 0;
const QUANTITY: usize = 1;
const VALUE: usize = 2;
const REQUIRED: usize = 3;
const UNIT: usize = 4;
const RESULT: usize = 5;
const BOLT: usize = 6;
const PERCENT: f64 = 100.0;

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

/// The fastener type that the table belongs to.
fn kind_of<'a>(session: &'a Session, table: &ResultTable) -> Option<&'a Fastener> {
    let joint = &session.joint;
    let used = joint.used_fasteners();
    let mut kinds = used.iter().filter_map(|&index| joint.fasteners.get(index));
    if table.subject.is_empty() {
        kinds.next()
    } else {
        kinds.find(|kind| kind.name == table.subject)
    }
}

/// The value of the same check in the control calculation.
fn control_value(control: &[ResultTable], subject: &str, row: &[Cell]) -> String {
    let own = control.iter().filter(|table| table.subject == subject);
    let mut rows = own.flat_map(|table| &table.rows);
    let same = rows.find(|other| other[QUANTITY] == row[QUANTITY] && has_verdict(other));
    same.map_or_else(
        || tr("report.no_control").to_string(),
        |other| with_unit(&other[VALUE], &other[UNIT]),
    )
}

/// Writes the cell of a column from a table and one of its rows.
type Writer<'a> = Box<dyn Fn(&ResultTable, &[Cell]) -> String + 'a>;

/// One column of the table.
struct Column<'a> {
    head: &'static str,
    numeric: bool,
    cell: Writer<'a>,
}

fn column<'a>(
    head: &'static str,
    numeric: bool,
    cell: impl Fn(&ResultTable, &[Cell]) -> String + 'a,
) -> Column<'a> {
    let cell = Box::new(cell);
    Column {
        head,
        numeric,
        cell,
    }
}

fn plain<'a>(head: &'static str, numeric: bool, place: usize) -> Column<'a> {
    column(head, numeric, move |_, row| cell_text(&row[place], 0))
}

/// Every check with its value, the required one and the bolt that decides.
/// With the loads of the finite element model the control calculation
/// stands beside the value, or the ground of the check where there is none.
pub(super) fn table(session: &Session, checked: &Checked, tables: &[ResultTable]) -> TextTable {
    let limits = limits(&session.joint);
    let fem = session.fem.enabled;
    let covered = limits.is_empty();
    let control = checked.control.as_deref().unwrap_or_default();
    let mut columns = Vec::new();
    if tables.len() > 1 {
        columns.push(column("input.fastener", false, |table, _| {
            markup::literal(&table.subject)
        }));
    }
    columns.push(plain("col.step", false, STEP));
    columns.push(plain("col.quantity", false, QUANTITY));
    let value = if fem { "report.with_fem" } else { "col.value" };
    columns.push(column(value, true, |_, row| {
        with_unit(&row[VALUE], &row[UNIT])
    }));
    if fem && covered {
        columns.push(column("report.control", true, |table, row| {
            control_value(control, &table.subject, row)
        }));
    }
    columns.push(plain("col.required", true, REQUIRED));
    columns.push(plain("col.governing", false, BOLT));
    if fem && !covered {
        columns.push(column("col.basis", false, |table, row| {
            let key = match &row[QUANTITY] {
                Cell::Label(key) => key,
                _ => "",
            };
            let kind = kind_of(session, table);
            let ground = kind.map(|kind| standing::of_check(key, kind, &limits));
            ground.map_or("", standing::Standing::text).to_string()
        }));
    }
    columns.push(plain("col.result", false, RESULT));
    let mut rows = Vec::new();
    for table in tables {
        for row in table.rows.iter().filter(|row| has_verdict(row)) {
            let cells = columns.iter().map(|column| (column.cell)(table, row));
            rows.push(cells.collect());
        }
    }
    TextTable {
        caption: String::new(),
        head: columns
            .iter()
            .map(|column| tr(column.head).to_string())
            .collect(),
        numeric: columns.iter().map(|column| column.numeric).collect(),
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
pub(super) fn tightest(tables: &[ResultTable]) -> Option<String> {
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
pub(super) fn unchecked(tables: &[ResultTable]) -> Vec<String> {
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
