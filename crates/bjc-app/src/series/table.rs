// BoltJointCheck - crates/bjc-app/src/series/table.rs
// The curve as a table for the spreadsheet.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io;
use std::path::Path;

use bjc_core::replace_file::replace_file;

use super::curve::Curve;
use super::words;
use crate::i18n::tr;
use crate::report::{csv, margins, TextTable};
use crate::texts::{plain_number, with_unit};

/// One line for every point: value, verdict and the reserve of each check.
pub fn table(curve: &Curve) -> TextTable {
    let value = match curve.unit.as_str() {
        "" => curve.title.clone(),
        unit => with_unit(&curve.title, unit),
    };
    let lines = curve.lines();
    let mut head = vec![value, tr("queue.result").to_string()];
    head.extend(lines.iter().map(|line| line.check.clone()));
    let row = |(place, point): (usize, &super::curve::Point)| {
        let mut cells = vec![
            plain_number(point.value),
            words::verdict(point.verdict).to_string(),
        ];
        let reserves = lines.iter().map(|line| line.reserves[place]);
        cells.extend(reserves.map(|share| match share {
            Some(_) => margins::text(share),
            None => String::new(),
        }));
        cells
    };
    TextTable {
        caption: tr("series.title").to_string(),
        numeric: vec![false; head.len()],
        head,
        rows: curve.points.iter().enumerate().map(row).collect(),
    }
}

pub fn write(curve: &Curve, path: &Path) -> io::Result<()> {
    replace_file(path, csv::single(&table(curve)).as_bytes())
}
