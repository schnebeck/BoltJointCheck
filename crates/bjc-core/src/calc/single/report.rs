// BoltJointCheck - crates/bjc-core/src/calc/single/report.rs
// Result tables of the single-bolt verification.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{
    report_bearing, report_checks, report_countersunk, report_eccentric, report_engagement,
    report_shear, verify_all, Verification,
};
use crate::calc::CalcError;
use crate::fastener::Fastener;
use crate::model::{Bolt, Joint};
use crate::table::{Cell, Column, ResultTable};

const N_PER_KN: f64 = 1000.0;
const NMM_PER_NM: f64 = 1000.0;
/// Resiliences are reported in millionths of mm/N; the caret marks the exponent.
const RESILIENCE_SCALE: f64 = 1e6;
const UNIT_RESILIENCE: &str = "10^-6\u{202f}mm/N";

/// The tables of every verification. With more than one fastener type in
/// use each table names its type as subject.
pub fn tables(joint: &Joint) -> Result<Vec<ResultTable>, CalcError> {
    let results = verify_all(joint)?;
    let several = results.len() > 1;
    let mut tables = Vec::new();
    for result in &results {
        let fastener = &joint.fasteners[result.fastener];
        let subject = if several { fastener.name.as_str() } else { "" };
        let found = type_tables(result, joint);
        tables.extend(found.into_iter().map(|table| table.about(subject)));
    }
    Ok(tables)
}

fn type_tables(result: &Verification, joint: &Joint) -> Vec<ResultTable> {
    let mut bolts = joint.bolts();
    bolts.retain(|bolt| bolt.fastener == result.fastener);
    let nut = &joint.fasteners[result.fastener].nut;
    let mut tables = vec![
        report_checks::table(result, &bolts, nut),
        report_bearing::table(&result.checks.bearings),
    ];
    tables.extend(report_shear::table(result, &bolts, joint));
    if let Some(engagement) = &result.checks.engagement {
        tables.push(report_engagement::table(engagement));
    }
    let fastener = &joint.fasteners[result.fastener];
    tables.push(preload_table(result, &bolts, fastener));
    tables.extend(super::report_yielding::table(result));
    tables.push(resilience_table(result));
    tables.extend(super::report_outer::table(result, &bolts));
    tables.extend(report_eccentric::table(result, joint.assembly.load_ratio));
    tables.push(demands_table(result, &bolts));
    tables.extend(report_countersunk::table(result, fastener, joint));
    tables
}

pub(super) fn quantity(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

pub(super) fn quantity_columns() -> Vec<Column> {
    vec![
        Column::text("col.quantity"),
        Column::number("col.value", "", 3),
        Column::text("col.unit"),
    ]
}

pub(super) fn resilience_table(result: &Verification) -> ResultTable {
    let resilience = &result.resilience;
    let introduction = match resilience.introduction {
        Some(factor) => quantity("sym.introduction", factor, ""),
        None => vec![
            Cell::Label("sym.introduction"),
            Cell::Label("introduction.rigid_values"),
            Cell::text(""),
        ],
    };
    ResultTable {
        title: "table.resilience",
        subject: String::new(),
        columns: quantity_columns(),
        rows: vec![
            quantity("sym.clamp_length", resilience.clamp_length, "mm"),
            quantity("sym.solid_bearing", resilience.bearing, "mm"),
            quantity("sym.cone_tangent", resilience.cone_tangent, ""),
            quantity("sym.limit_diameter", resilience.limit_diameter, "mm"),
            quantity(
                "sym.bolt_resilience",
                resilience.bolt * RESILIENCE_SCALE,
                UNIT_RESILIENCE,
            ),
            quantity(
                "sym.parts_resilience",
                resilience.parts * RESILIENCE_SCALE,
                UNIT_RESILIENCE,
            ),
            quantity(
                report_eccentric::load_factor_key(result),
                resilience.load_factor,
                "",
            ),
            introduction,
            quantity("sym.factor_bolt", resilience.factor_bolt, ""),
            quantity("sym.factor_clamp", resilience.factor_clamp, ""),
        ],
    }
}

fn preload_table(result: &Verification, bolts: &[Bolt], fastener: &Fastener) -> ResultTable {
    let preload = &result.preload;
    let governing = vec![
        Cell::Label("sym.governing_bolt"),
        Cell::text(&bolts[preload.governing].name),
        Cell::text(""),
    ];
    let mut rows = vec![
        quantity(
            "sym.embedding_loss",
            preload.embedding_loss / N_PER_KN,
            "kN",
        ),
        governing,
        quantity(
            "sym.thermal_change",
            preload.thermal.change / N_PER_KN,
            "kN",
        ),
        quantity("sym.preload_min", preload.required_min / N_PER_KN, "kN"),
        quantity("sym.preload_max", preload.required_max / N_PER_KN, "kN"),
        quantity("sym.preload_permitted", preload.permitted / N_PER_KN, "kN"),
    ];
    // With moduli that drop at the operating temperature Delta F_Vth of
    // Eq. (117) depends on the preload: at F_Mzul for R8 and at
    // F_Mzul / alpha_A - F_Z for R12.
    let thermal = preload.thermal;
    if thermal.modulus_loss != 0.0 {
        let room = preload.permitted / fastener.tightening_factor - preload.embedding_loss;
        let smallest = thermal.at(room) / N_PER_KN;
        rows.insert(3, quantity("sym.thermal_change_min", smallest, "kN"));
        let largest = thermal.at(preload.permitted) / N_PER_KN;
        rows.insert(3, quantity("sym.thermal_change_max", largest, "kN"));
    }
    // A tightening beyond the yield point is controlled by angle or yield,
    // not by torque; R13 does not apply.
    if result.checks.yielding.is_none() {
        rows.push(quantity("sym.torque", preload.torque / NMM_PER_NM, "Nm"));
    }
    ResultTable {
        title: "table.preload",
        subject: String::new(),
        columns: quantity_columns(),
        rows,
    }
}

fn demands_table(result: &Verification, bolts: &[Bolt]) -> ResultTable {
    let rows = bolts
        .iter()
        .zip(&result.preload.demands)
        .map(|(bolt, demand)| {
            vec![
                Cell::text(&bolt.name),
                Cell::Number(demand.axial),
                Cell::Number(demand.shear),
                Cell::Number(demand.clamp_required),
                Cell::Number(demand.preload_min),
                Cell::Number(demand.clamp_residual),
                demand.slip_safety.map_or(Cell::text(""), Cell::Number),
            ]
        })
        .collect();
    ResultTable {
        title: "table.bolt_demands",
        subject: String::new(),
        columns: vec![
            Column::text("col.bolt"),
            Column::number("col.axial", "N", 0),
            Column::number("col.shear", "N", 0),
            Column::number("col.clamp_required", "N", 0),
            Column::number("col.preload_min", "N", 0),
            Column::number("col.clamp_residual", "N", 0),
            Column::number("col.slip_safety", "", 2),
        ],
        rows,
    }
}
