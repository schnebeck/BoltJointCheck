// BoltJointCheck - crates/bjc-core/src/calc/single/report_engagement.rs
// Result table of the length of thread engagement, step R11.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::engagement::Engagement;
use crate::table::{Cell, Column, ResultTable};

fn quantity(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

fn label(key: &'static str, value: &'static str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Label(value), Cell::text("")]
}

pub(super) fn table(engagement: &Engagement) -> ResultTable {
    let critical = if engagement.internal_critical() {
        "engagement.internal"
    } else {
        "engagement.bolt"
    };
    let widening = match engagement.widening {
        Some(factor) => quantity("sym.engagement_widening", factor, ""),
        None => label("sym.engagement_widening", "engagement.outside"),
    };
    let required = match engagement.required {
        Some(length) => quantity("sym.engagement_required", length, "mm"),
        None => label("sym.engagement_required", "engagement.outside"),
    };
    ResultTable {
        title: "table.engagement",
        subject: String::new(),
        columns: vec![
            Column::text("col.quantity"),
            Column::number("col.value", "", 3),
            Column::text("col.unit"),
        ],
        rows: vec![
            quantity("sym.strength_ratio", engagement.strength_ratio, ""),
            label("sym.critical_thread", critical),
            quantity("sym.material_ratio", engagement.material_ratio, ""),
            widening,
            quantity("sym.engagement_bending", engagement.bending, ""),
            required,
            quantity("sym.engagement_available", engagement.available, "mm"),
        ],
    }
}
