// BoltJointCheck - crates/bjc-core/src/calc/bedded_report.rs
// Result tables of the elastically bedded beam.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use super::bedded::{distribute, BeddedBeam, Stiffness};
use super::CalcError;
use crate::model::Joint;
use crate::table::{Cell, Column, ResultTable};

const NMM_PER_NM: f64 = 1000.0;

fn quantity(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

fn stiffness_key(stiffness: Stiffness) -> &'static str {
    match stiffness {
        Stiffness::Rigid => "bedded.rigid",
        Stiffness::Bending => "bedded.bending",
        Stiffness::Wavy => "bedded.wavy",
    }
}

fn model_table(beam: &BeddedBeam) -> ResultTable {
    let behaviour = vec![
        Cell::Label("sym.beam_behaviour"),
        Cell::Label(stiffness_key(beam.stiffness())),
        Cell::text(""),
    ];
    // A whole number: shown without decimals.
    let count = vec![
        Cell::Label("sym.bolt_count"),
        Cell::text(&beam.row.order.len().to_string()),
        Cell::text(""),
    ];
    ResultTable {
        title: "table.bedded_model",
        subject: String::new(),
        columns: vec![
            Column::text("col.quantity"),
            Column::number("col.value", "", 3),
            Column::text("col.unit"),
        ],
        rows: vec![
            count,
            quantity("sym.row_pitch", beam.row.pitch, "mm"),
            quantity("sym.beam_length", beam.row.length(), "mm"),
            quantity("sym.beam_width", beam.width, "mm"),
            quantity("sym.beam_height", beam.height, "mm"),
            quantity("sym.beam_inertia", beam.inertia, "mm^4"),
            quantity("sym.bedding_height", beam.bedding_height, "mm"),
            quantity("sym.bedding_low", beam.bedding_range[0], "mm"),
            quantity("sym.bedding_high", beam.bedding_range[1], "mm"),
            quantity("sym.bedding_modulus", beam.bedding, "N/mm^3"),
            quantity("sym.elastic_length", beam.elastic_length, "mm"),
            quantity("sym.length_ratio", beam.lambda, ""),
            behaviour,
            quantity("sym.end_force", beam.end_force, "N"),
            quantity("sym.end_moment", beam.end_moment / NMM_PER_NM, "Nm"),
        ],
    }
}

fn loads_table(beam: &BeddedBeam, joint: &Joint) -> ResultTable {
    let rows = beam
        .row
        .order
        .iter()
        .enumerate()
        .map(|(step, index)| {
            vec![
                Cell::text(&joint.bolts()[*index].name),
                Cell::Number((step + 1) as f64),
                Cell::Number((step + 1) as f64 * beam.row.pitch),
                Cell::Number(beam.loads[step]),
                Cell::Number(beam.rigid_loads[step]),
            ]
        })
        .collect();
    ResultTable {
        title: "table.bedded_loads",
        subject: String::new(),
        columns: vec![
            Column::text("col.bolt"),
            Column::number("col.row_index", "", 0),
            Column::number("col.row_position", "mm", 1),
            Column::number("col.axial_bedded", "N", 1),
            Column::number("col.axial_rigid", "N", 1),
        ],
        rows,
    }
}

pub fn tables(joint: &Joint) -> Result<Vec<ResultTable>, CalcError> {
    let beam = distribute(joint)?;
    Ok(vec![model_table(&beam), loads_table(&beam, joint)])
}
