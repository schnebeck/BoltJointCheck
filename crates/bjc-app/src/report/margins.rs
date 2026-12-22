// BoltJointCheck - crates/bjc-app/src/report/margins.rs
// Reserve of each check against its requirement, and the smallest one.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::table::Cell;

use super::safeties::{QUANTITY, REQUIRED, VALUE};
use super::sheet::NARROW_SPACE;
use crate::i18n::{fill, tr};
use crate::texts::format_number;

const PERCENT: f64 = 100.0;

/// A line of the table of the safeties with its reserve.
pub(crate) struct Margin {
    pub step: String,
    pub quantity: String,
    /// The fastener type of the line; empty in a joint of one type.
    pub subject: String,
    pub share: Option<f64>,
}

/// How far the value stands from the required one, as a share of it.
pub(crate) fn reserve(row: &[Cell]) -> Option<f64> {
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

/// The reserve that decides the check: the smaller one of the value and of
/// the same check in the control calculation.
pub(super) fn deciding(row: &[Cell], control: Option<&[Cell]>) -> Option<f64> {
    let own = reserve(row);
    let other = control.and_then(reserve);
    match (own, other) {
        (Some(own), Some(other)) => Some(own.min(other)),
        (own, other) => own.or(other),
    }
}

/// The reserve in percent with its sign; a dash where the check has none.
pub(crate) fn text(share: Option<f64>) -> String {
    let Some(share) = share else {
        return tr("report.no_control").to_string();
    };
    let number = format_number(share * PERCENT, 1);
    let sign = if number.starts_with(tr("format.minus")) {
        ""
    } else {
        "+"
    };
    format!("{sign}{number}{NARROW_SPACE}%")
}

/// The check with the smallest reserve and that reserve.
pub(crate) fn tightest(margins: &[Margin]) -> Option<(&Margin, f64)> {
    let known = margins
        .iter()
        .filter_map(|margin| margin.share.map(|share| (margin, share)));
    known.min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The count of the checks and the one with the smallest reserve. The step
/// names the check as the table shows it; a step with several lines there
/// adds its quantity, a joint of several types the type.
pub(super) fn sentence(margins: &[Margin]) -> Option<String> {
    let (tight, share) = tightest(margins)?;
    let same = |margin: &&Margin| margin.step == tight.step && margin.subject == tight.subject;
    let mut name = tight.step.clone();
    if margins.iter().filter(same).count() > 1 {
        name = format!("{name} {}", tight.quantity);
    }
    if !tight.subject.is_empty() {
        name = format!("{name} ({})", tight.subject);
    }
    let count = margins.len().to_string();
    let percent = format_number(share * PERCENT, 1);
    Some(fill("report.tightest", &[&count, &name, &percent]))
}
