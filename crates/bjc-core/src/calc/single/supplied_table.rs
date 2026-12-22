// BoltJointCheck - crates/bjc-core/src/calc/single/supplied_table.rs
// Table of the loads that the verification takes from a model.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::report;
use super::supplied::Taken;
use super::supplied_preload::Required;
use crate::model::Bolt;
use crate::table::{Cell, ResultTable};

const N_PER_KN: f64 = 1000.0;
const NMM_PER_NM: f64 = 1000.0;

fn quantity(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

/// The loads taken from the model and the preloads of the verification.
pub(super) fn taken_table(
    taken: &Taken,
    bolts: &[Bolt],
    preload: &super::Preload,
    largest: f64,
) -> ResultTable {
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
    if let Some([force, stress]) = taken.lower {
        let rows = [
            quantity("sym.added_force_lower", force / N_PER_KN, "kN"),
            quantity("sym.added_stress_lower", stress, "MPa"),
        ];
        table.rows.splice(6..6, rows);
    }
    // Another bolt can carry the largest force with less bending.
    if largest > taken.force.max(0.0) {
        let row = quantity("sym.added_force_max", largest / N_PER_KN, "kN");
        table.rows.insert(3, row);
    }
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
