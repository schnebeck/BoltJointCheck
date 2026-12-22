// BoltJointCheck - crates/bjc-core/src/calc/single/report_countersunk.rs
// Result table of a countersunk head: its values and the basis of each.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every value that rests on an assumption outside VDI 2230 names it in
//! the last column, so the report keeps them apart from the guideline.

use super::bearing::Face;
use super::tightening::friction_seat;
use super::Verification;
use crate::fastener::Fastener;
use crate::model::Joint;
use crate::table::{Cell, Column, ResultTable};

const N_PER_KN: f64 = 1000.0;

fn row(key: &'static str, value: f64, unit: &str, basis: &'static str) -> Vec<Cell> {
    vec![
        Cell::Label(key),
        Cell::Number(value),
        Cell::text(unit),
        Cell::Label(basis),
    ]
}

/// The table of a countersunk head; none for other heads.
pub(super) fn table(
    result: &Verification,
    fastener: &Fastener,
    joint: &Joint,
) -> Option<ResultTable> {
    let cone = fastener.cone()?;
    let kind = joint.assembly.joint_kind;
    let (friction_diameter, factor) = match friction_seat(fastener, kind) {
        (diameter, factor) if factor > 1.0 => (diameter, factor),
        _ => (cone.bearing_diameter(), cone.friction_factor()),
    };
    let in_cone = |bearing: &&super::bearing::Bearing| bearing.face == Face::HeadInCountersink;
    let bearings = &result.checks.bearings;
    let area = bearings
        .iter()
        .find(in_cone)
        .map_or(0.0, |bearing| bearing.area);
    let mut rows = vec![
        row("sym.cone_inner", cone.inner, "mm", "basis.cone_ring"),
        row("sym.cone_outer", cone.outer, "mm", "basis.cone_ring"),
        row(
            "sym.cone_friction",
            factor * fastener.friction_head,
            "",
            "basis.cone_friction",
        ),
        row(
            "sym.cone_friction_diameter",
            friction_diameter,
            "mm",
            "basis.cone_friction",
        ),
        row("sym.cone_area", area, "mm^2", "basis.cone_pressure"),
        row(
            "sym.head_length",
            result.resilience.pieces.head.length,
            "mm",
            "basis.head_length",
        ),
        row(
            "sym.cone_bearing",
            cone.bearing_diameter(),
            "mm",
            "basis.cone_bearing",
        ),
        row(
            "sym.cone_clamp_start",
            cone.bearing_depth(),
            "mm",
            "basis.cone_clamp",
        ),
    ];
    if let Some(capacity) = &result.checks.head_capacity {
        let head_basis = if capacity.tabled {
            "basis.breaking_table"
        } else {
            "basis.breaking_share"
        };
        rows.extend([
            row(
                "sym.breaking_full",
                capacity.full / N_PER_KN,
                "kN",
                "basis.breaking_full",
            ),
            row(
                "sym.breaking_head",
                capacity.reduced / N_PER_KN,
                "kN",
                head_basis,
            ),
            row(
                "sym.bolt_load",
                capacity.bolt_load / N_PER_KN,
                "kN",
                "basis.bolt_load",
            ),
            row(
                "sym.head_safety",
                capacity.safety,
                "",
                "basis.head_capacity",
            ),
        ]);
    }
    Some(ResultTable {
        title: "table.countersunk",
        subject: String::new(),
        columns: vec![
            Column::text("col.quantity"),
            Column::number("col.value", "", 3),
            Column::text("col.unit"),
            Column::text("col.basis"),
        ],
        rows,
    })
}
