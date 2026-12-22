// BoltJointCheck - crates/bjc-app/src/report/fastener_lines.rs
// Lines of a report table with one column for every fastener type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::fastener::Fastener;
use bjc_core::fittings::Washer;

use super::fasteners::{UNIT_LENGTH, UNIT_STRESS};
use crate::i18n::{fill, tr};
use crate::texts::plain_number as number;

/// Name, unit and value of one size of a washer.
type WasherField = (&'static str, &'static str, fn(&Washer) -> f64);

/// The lines of one table and the types of its columns.
pub(super) struct Lines<'a> {
    pub kinds: &'a [Fastener],
    pub rows: Vec<Vec<String>>,
}

impl Lines<'_> {
    pub fn text(&mut self, name: &str, unit: &str, cell: impl Fn(&Fastener) -> Option<String>) {
        let cells: Vec<Option<String>> = self.kinds.iter().map(cell).collect();
        if cells.iter().all(Option::is_none) {
            return;
        }
        let mut row = vec![name.to_string()];
        row.extend(cells.into_iter().map(Option::unwrap_or_default));
        row.push(unit.to_string());
        self.rows.push(row);
    }

    pub fn value(
        &mut self,
        key: &'static str,
        unit: &str,
        cell: impl Fn(&Fastener) -> Option<f64>,
    ) {
        self.text(tr(key), unit, |kind| cell(kind).map(number));
    }

    pub fn label(&mut self, key: &'static str, cell: impl Fn(&Fastener) -> &'static str) {
        self.text(tr(key), "", |kind| Some(cell(kind).to_string()));
    }

    /// Lines of the washer that `pick` finds at a type; every name carries
    /// the place of the washer.
    pub fn washer(&mut self, place: &'static str, pick: impl Fn(&Fastener) -> Option<&Washer>) {
        let fields: [WasherField; 5] = [
            ("assembly.washer_inner", UNIT_LENGTH, |washer| washer.inner),
            ("assembly.washer_outer", UNIT_LENGTH, |washer| washer.outer),
            ("assembly.washer_thickness", UNIT_LENGTH, |washer| {
                washer.thickness
            }),
            ("assembly.washer_limit", UNIT_STRESS, |washer| {
                washer.limit_pressure
            }),
            ("assembly.washer_modulus", UNIT_STRESS, |washer| {
                washer.modulus
            }),
        ];
        for (key, unit, field) in fields {
            let name = fill("report.washer_value", &[tr(place), tr(key)]);
            self.text(&name, unit, |kind| pick(kind).map(field).map(number));
        }
        let name = fill(
            "report.washer_value",
            &[tr(place), tr("assembly.washer_limit_hot")],
        );
        self.text(&name, UNIT_STRESS, |kind| {
            pick(kind)?.limit_pressure_hot.map(number)
        });
    }
}
