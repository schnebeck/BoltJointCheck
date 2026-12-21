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
use super::sheet::NARROW_SPACE;
use crate::i18n::{fill, tr};
use crate::markup;
use crate::session::{Checked, Session};
use crate::standing;
use crate::texts::{cell_text, format_number};
use crate::verdict;
use crate::verified::{self, judged};

/// Places of the cells in a row of the table of the checks.
const STEP: usize = 0;
const QUANTITY: usize = 1;
const VALUE: usize = 2;
const REQUIRED: usize = 3;
const UNIT: usize = 4;
const RESULT: usize = 5;
const BOLT: usize = 6;
const PERCENT: f64 = 100.0;
/// Decimal places of the values; bounds have their own format.
const DECIMALS: usize = 3;

/// The value with the unit behind it, where it has one.
fn with_unit(value: &Cell, unit: &Cell) -> String {
    let text = cell_text(value, DECIMALS);
    match cell_text(unit, 0).as_str() {
        "" => text,
        unit => format!("{text}{NARROW_SPACE}{unit}"),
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
    let same = rows.find(|other| other[QUANTITY] == row[QUANTITY] && judged(other));
    same.map_or_else(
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
    // The limit of the open share stands for the mesh, not for a margin.
    if row[QUANTITY] == Cell::Label("sym.opened_share") {
        return None;
    }
    match (&row[VALUE], &row[REQUIRED]) {
        (Cell::Number(value), Cell::AtLeast(least)) if *least > 0.0 => Some(value / least - 1.0),
        (Cell::Number(value), Cell::AtMost(most)) if *value > 0.0 => Some(most / value - 1.0),
        _ => None,
    }
}

/// The passed checks of the table above and the one with the smallest
/// reserve. The step names the check as the table shows it; a step with
/// several rows there adds its quantity.
pub(super) fn tightest(tables: &[ResultTable], shown: &TextTable) -> Option<String> {
    let rows = tables.iter().flat_map(|table| &table.rows);
    let reserves = rows
        .filter(|row| judged(row))
        .filter_map(|row| reserve(row).map(|share| (row, share)));
    let (row, share) = reserves.min_by(|a, b| a.1.total_cmp(&b.1))?;
    let percent = format_number(share * PERCENT, 1);
    let step = cell_text(&row[STEP], 0);
    let alike = shown.rows.iter().filter(|line| line[0] == step).count();
    let name = match alike {
        0 | 1 => step,
        _ => format!("{step} {}", cell_text(&row[QUANTITY], 0)),
    };
    let count = shown.rows.len().to_string();
    Some(fill("report.tightest", &[&count, &name, &percent]))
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
