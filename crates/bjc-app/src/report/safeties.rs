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
use super::margins::{self, Margin};
use super::sheet::NARROW_SPACE;
use crate::i18n::{fill, tr};
use crate::markup;
use crate::session::{Checked, Session};
use crate::standing;
use crate::texts::cell_text;
use crate::verdict;
use crate::verified::{self, judged};

/// Places of the cells in a row of the table of the checks.
const STEP: usize = 0;
pub(super) const QUANTITY: usize = 1;
pub(super) const VALUE: usize = 2;
pub(super) const REQUIRED: usize = 3;
const UNIT: usize = 4;
const RESULT: usize = 5;
const BOLT: usize = 6;
/// Decimal places of the values; bounds have their own format.
const DECIMALS: usize = 3;

/// The value with the unit behind it, where it has one; an empty cell stays
/// empty.
fn with_unit(value: &Cell, unit: &Cell) -> String {
    let text = cell_text(value, DECIMALS);
    match cell_text(unit, 0).as_str() {
        "" => text,
        _ if text.is_empty() => text,
        unit => format!("{text}{NARROW_SPACE}{unit}"),
    }
}

/// The fastener type that the table belongs to.
fn kind_of<'a>(session: &'a Session, table: &ResultTable) -> Option<&'a Fastener> {
    let joint = &session.joint;
    let used = joint.used_fasteners();
    let mut kinds = used.iter();
    let index = if table.subject.is_empty() {
        kinds.next()
    } else {
        kinds.find(|&&index| joint.fastener_label(index) == table.subject)
    };
    joint.fasteners.get(*index?)
}

/// The same check in the control calculation.
fn control_row<'a>(control: &'a [ResultTable], subject: &str, row: &[Cell]) -> Option<&'a [Cell]> {
    let own = control.iter().filter(|table| table.subject == subject);
    let mut rows = own.flat_map(|table| &table.rows);
    let same = rows.find(|other| other[QUANTITY] == row[QUANTITY] && judged(other));
    same.map(|other| other.as_slice())
}

/// The value of the same check in the control calculation.
fn control_value(control: &[ResultTable], subject: &str, row: &[Cell]) -> String {
    control_row(control, subject, row).map_or_else(
        || tr("report.no_control").to_string(),
        |other| with_unit(&other[VALUE], &other[UNIT]),
    )
}

/// One line of the table: a check of `table`, or one that only the control
/// calculation makes.
struct Entry<'a> {
    table: &'a ResultTable,
    row: &'a [Cell],
    control_only: bool,
}

fn judged_rows(table: &ResultTable, control_only: bool) -> Vec<Entry<'_>> {
    let rows = table.rows.iter().filter(|row| judged(row));
    rows.map(|row| Entry {
        table,
        row,
        control_only,
    })
    .collect()
}

/// The checks of `tables`; those that only the control makes follow the
/// checks of the same step.
fn entries<'a>(tables: &'a [ResultTable], only: &'a [ResultTable]) -> Vec<Entry<'a>> {
    let mut found = Vec::new();
    for table in tables {
        let mut lines = judged_rows(table, false);
        for extra in only.iter().filter(|other| other.subject == table.subject) {
            for entry in judged_rows(extra, true) {
                let same = |line: &Entry| line.row[STEP] == entry.row[STEP];
                let place = lines.iter().rposition(same);
                lines.insert(place.map_or(lines.len(), |index| index + 1), entry);
            }
        }
        found.extend(lines);
    }
    found
}

/// Writes the cell of a column in a line of the table.
type Writer<'a> = Box<dyn Fn(&Entry) -> String + 'a>;

/// One column of the table.
struct Column<'a> {
    head: &'static str,
    numeric: bool,
    cell: Writer<'a>,
}

fn column<'a>(
    head: &'static str,
    numeric: bool,
    cell: impl Fn(&Entry) -> String + 'a,
) -> Column<'a> {
    let cell = Box::new(cell);
    Column {
        head,
        numeric,
        cell,
    }
}

fn plain<'a>(head: &'static str, numeric: bool, place: usize) -> Column<'a> {
    column(head, numeric, move |entry| cell_text(&entry.row[place], 0))
}

fn value(entry: &Entry) -> String {
    if entry.control_only {
        return tr("report.no_control").to_string();
    }
    with_unit(&entry.row[VALUE], &entry.row[UNIT])
}

/// The reserve of a line; beside a control calculation the smaller one.
fn margin(entry: &Entry, control: Option<&[ResultTable]>) -> Option<f64> {
    let subject = &entry.table.subject;
    let paired = control.and_then(|control| control_row(control, subject, entry.row));
    margins::deciding(entry.row, paired)
}

/// Every check with its value, the required one, its reserve and the bolt
/// that decides. With the loads of the finite element model the control
/// calculation stands beside the value, or the ground of the check where
/// there is none. Each line comes with its reserve for the sentence below.
pub(crate) fn table(
    session: &Session,
    checked: &Checked,
    tables: &[ResultTable],
) -> (TextTable, Vec<Margin>) {
    let limits = limits(&session.joint);
    let fem = session.fem.enabled;
    let covered = limits.is_empty();
    let control = checked.control.as_deref().unwrap_or_default();
    let paired = (fem && covered).then_some(control);
    let mut columns = Vec::new();
    if tables.len() > 1 {
        columns.push(column("input.fastener", false, |entry| {
            markup::literal(&entry.table.subject)
        }));
    }
    columns.push(plain("col.step", false, STEP));
    columns.push(plain("col.quantity", false, QUANTITY));
    let head = if fem { "report.with_fem" } else { "col.value" };
    columns.push(column(head, true, value));
    if fem && covered {
        columns.push(column("report.control", true, |entry| {
            control_value(control, &entry.table.subject, entry.row)
        }));
    }
    columns.push(column("col.required", true, |entry| {
        with_unit(&entry.row[REQUIRED], &entry.row[UNIT])
    }));
    columns.push(column("col.reserve", true, move |entry| {
        margins::text(margin(entry, paired))
    }));
    columns.push(plain("col.governing", false, BOLT));
    if fem && !covered {
        columns.push(column("col.basis", false, |entry| {
            let key = match &entry.row[QUANTITY] {
                Cell::Label(key) => key,
                _ => "",
            };
            let kind = kind_of(session, entry.table);
            let ground = kind.map(|kind| standing::of_check(key, kind, &limits));
            ground.map_or("", standing::Standing::text).to_string()
        }));
    }
    columns.push(plain("col.result", false, RESULT));
    let only = verified::control_only(checked, tables);
    let lines = entries(tables, &only);
    let cells = |entry: &Entry| columns.iter().map(|column| (column.cell)(entry)).collect();
    let rows = lines.iter().map(cells).collect();
    let several = tables.len() > 1;
    let subject = |entry: &Entry| match several {
        true => markup::literal(&entry.table.subject),
        false => String::new(),
    };
    let found = lines.iter().map(|entry| Margin {
        step: cell_text(&entry.row[STEP], 0),
        quantity: cell_text(&entry.row[QUANTITY], 0),
        subject: subject(entry),
        share: margin(entry, paired),
    });
    let shown = TextTable {
        caption: String::new(),
        head: columns
            .iter()
            .map(|column| tr(column.head).to_string())
            .collect(),
        numeric: columns.iter().map(|column| column.numeric).collect(),
        rows,
    };
    (shown, found.collect())
}

/// Steps that have no value to check, each with its reason.
pub(super) fn unchecked(tables: &[ResultTable]) -> Vec<String> {
    let mut found = Vec::new();
    for row in tables.iter().flat_map(|table| &table.rows) {
        let reason = matches!(&row[VALUE], Cell::Label(key) if key.starts_with(verdict::SECTION));
        if !reason || judged(row) || row[RESULT] != Cell::text("") {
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
