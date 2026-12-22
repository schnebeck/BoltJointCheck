// BoltJointCheck - crates/bjc-core/src/calc/single/supplied_report.rs
// Result tables of the single-bolt verification with bolt loads from a model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tables follow the steps of VDI 2230 Blatt 2:2014-12, 7.4. Steps
//! that need what the model does not deliver carry the remark that they
//! are not evaluated.

use super::supplied::{Slip, Supplied, Taken, OPENED_LIMIT};
use super::supplied_preload::Required;
use super::{
    report, report_bearing, report_checks, report_countersunk, report_engagement, report_shear,
    verify_supplied,
};
use crate::calc::CalcError;
use crate::model::{Bolt, Joint};
use crate::table::{Cell, ResultTable};

const N_PER_KN: f64 = 1000.0;
const NMM_PER_NM: f64 = 1000.0;
pub(super) const PERCENT: f64 = 100.0;

fn remark(step: &str, key: &'static str, remark: &'static str) -> Vec<Cell> {
    vec![
        Cell::text(step),
        Cell::Label(key),
        Cell::Label(remark),
        Cell::text(""),
        Cell::text(""),
    ]
}

/// Row of R9 where the alternating stress is not evaluated.
pub(super) fn fatigue_row() -> Vec<Cell> {
    remark("R9", "sym.fatigue_safety", "verdict.second_case")
}

/// Row of R9 for a stainless steel bolt without a fatigue limit.
pub(super) fn stainless_fatigue_row() -> Vec<Cell> {
    remark("R9", "sym.fatigue_safety", "verdict.no_fatigue_limit")
}

/// Row of R2 for lifting off: the share of the interface that the working
/// loads open; none for the loads of the model calculation.
pub(super) fn opened_row(taken: Option<&Taken>) -> Option<Vec<Cell>> {
    let taken = taken?;
    let Some(opened) = taken.opened else {
        return Some(remark("R2", "sym.opened_share", "verdict.not_evaluated"));
    };
    let result = if opened <= OPENED_LIMIT {
        report_checks::verdict(true)
    } else {
        Cell::Label("verdict.partly_open")
    };
    Some(vec![
        Cell::text("R2"),
        Cell::Label("sym.opened_share"),
        Cell::Number(PERCENT * opened),
        Cell::text("%"),
        result,
    ])
}

/// Rows of R2 and R12 from the model.
pub(super) fn clamp_rows(taken: &Taken, required: f64) -> Vec<Vec<Cell>> {
    let mut rows = Vec::new();
    if taken.clamp_required > 0.0 {
        rows.push(match taken.residual {
            Some((_, residual)) => vec![
                Cell::text("R2"),
                Cell::Label("sym.clamp_residual_min"),
                Cell::Number(residual),
                Cell::text("N"),
                report_checks::verdict(residual >= taken.clamp_required),
            ],
            None => remark("R2", "sym.clamp_required", "verdict.not_evaluated"),
        });
    }
    let model = taken.slip_model.filter(|_| taken.slip != Slip::NoLoad);
    match taken.slip {
        Slip::NoLoad => rows.push(remark("R12", "sym.slip_global", "verdict.no_load")),
        // The safety at the bolts covers what Eq. (94) leaves open.
        Slip::Open if model.is_some() => {}
        Slip::Open => rows.push(remark("R12", "sym.slip_global", "verdict.not_evaluated")),
        Slip::Safety(safety) => rows.push(vec![
            Cell::text("R12"),
            Cell::Label("sym.slip_global"),
            Cell::Number(safety),
            Cell::text(""),
            report_checks::slip_verdict(safety, required),
        ]),
    }
    if let Some((_, safety)) = model {
        rows.push(vec![
            Cell::text("R12"),
            Cell::Label("sym.slip_safety"),
            Cell::Number(safety),
            Cell::text(""),
            report_checks::slip_verdict(safety, required),
        ]);
    }
    rows
}

fn quantity(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

/// The loads taken from the model and the preloads of the verification.
fn taken_table(taken: &Taken, bolts: &[Bolt], preload: &super::Preload) -> ResultTable {
    let governing = vec![
        Cell::Label("sym.highest_bolt"),
        Cell::text(&bolts[taken.bolt].name),
        Cell::text(""),
    ];
    let mut table = ResultTable {
        title: "table.supplied",
        subject: String::new(),
        columns: report::quantity_columns(),
        rows: vec![
            governing,
            quantity("sym.model_preload", taken.preload / N_PER_KN, "kN"),
            quantity("sym.added_force", taken.force / N_PER_KN, "kN"),
            quantity("sym.added_moment", taken.moment / NMM_PER_NM, "Nm"),
            quantity("sym.added_stress", taken.stress, "MPa"),
            quantity("sym.added_bending", taken.bending_stress, "MPa"),
            quantity(
                "sym.embedding_loss",
                preload.embedding_loss / N_PER_KN,
                "kN",
            ),
            quantity("sym.preload_permitted", preload.permitted / N_PER_KN, "kN"),
            quantity("sym.torque", preload.torque / NMM_PER_NM, "Nm"),
        ],
    };
    if let Some((bolt, residual)) = taken.residual {
        table.rows.push(vec![
            Cell::Label("sym.smallest_clamp_bolt"),
            Cell::text(&bolts[bolt].name),
            Cell::text(""),
        ]);
        table.rows.push(quantity(
            "sym.clamp_residual_min",
            residual / N_PER_KN,
            "kN",
        ));
        if taken.clamp_required > 0.0 {
            let required = taken.clamp_required / N_PER_KN;
            table
                .rows
                .push(quantity("sym.clamp_required", required, "kN"));
        }
    }
    if let Some(required) = taken.required {
        table.rows.extend(required_rows(&required, bolts, preload));
    }
    if let Some([force, stress]) = taken.lower {
        let rows = [
            quantity("sym.added_force_lower", force / N_PER_KN, "kN"),
            quantity("sym.added_stress_lower", stress, "MPa"),
        ];
        table.rows.splice(6..6, rows);
    }
    table
}

/// R5 and R6 from the clamp loads of the model at the governing bolt.
fn required_rows(required: &Required, bolts: &[Bolt], preload: &super::Preload) -> Vec<Vec<Cell>> {
    let in_kn = |value: f64| value / N_PER_KN;
    vec![
        vec![
            Cell::Label("sym.governing_bolt"),
            Cell::text(&bolts[required.bolt].name),
            Cell::text(""),
        ],
        quantity("sym.clamp_friction_model", in_kn(required.friction), "kN"),
        match required.opening {
            Some(opening) => quantity("sym.clamp_opening", in_kn(opening), "kN"),
            None => vec![
                Cell::Label("sym.clamp_opening"),
                Cell::Label("verdict.not_evaluated"),
                Cell::text(""),
            ],
        },
        quantity("sym.clamp_needed_model", in_kn(required.clamp), "kN"),
        quantity("sym.plate_relief_model", in_kn(required.relief), "kN"),
        quantity("sym.preload_min", in_kn(preload.required_min), "kN"),
        quantity("sym.preload_max", in_kn(preload.required_max), "kN"),
    ]
}

/// The tables of the verification of every fastener type in `supplied`,
/// each with the index of its type. With more than one type each table
/// names its type as subject.
pub fn tables(
    joint: &Joint,
    supplied: &[(usize, Supplied)],
) -> Result<Vec<ResultTable>, CalcError> {
    let several = supplied.len() > 1;
    let mut tables = Vec::new();
    for (kind, loads) in supplied {
        let result = verify_supplied(joint, *kind, loads)?;
        let taken = result.taken.ok_or(CalcError::NoBolts)?;
        let fastener = &joint.fasteners[*kind];
        let label = joint.fastener_label(*kind);
        let subject = if several { label.as_str() } else { "" };
        let mut bolts = joint.bolts();
        bolts.retain(|bolt| bolt.fastener == *kind);
        let mut found = vec![
            report_checks::table(&result, &bolts, &fastener.nut),
            report_bearing::table(&result.checks.bearings),
        ];
        found.extend(report_shear::table(&result, &bolts, joint));
        if let Some(engagement) = &result.checks.engagement {
            found.push(report_engagement::table(engagement));
        }
        found.push(taken_table(&taken, &bolts, &result.preload));
        found.push(report::resilience_table(&result));
        found.extend(report_countersunk::table(&result, fastener, joint));
        tables.extend(found.into_iter().map(|table| table.about(subject)));
    }
    Ok(tables)
}
