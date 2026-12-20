// BoltJointCheck - crates/bjc-app/src/fem_tables.rs
// Result tables of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The tables use the type of the other calculations, so window and report
//! show them alike.

use bjc_core::model::Joint;
use bjc_core::table::{Cell, Column, ResultTable};
use bjc_fem::result::{Analysis, InterfaceResult, TypeResult};

use crate::fem_compare;
use crate::fem_verify::highest;

/// Resiliences are shown in millionths of mm/N; the caret marks the exponent.
const RESILIENCE_SCALE: f64 = 1e6;
const UNIT_RESILIENCE: &str = "10^-6\u{202f}mm/N";
const PERCENT: f64 = 100.0;

fn table(title: &'static str, columns: Vec<Column>, rows: Vec<Vec<Cell>>) -> ResultTable {
    ResultTable {
        title,
        subject: String::new(),
        columns,
        rows,
    }
}

fn bolt_table(joint: &Joint, analysis: &Analysis) -> ResultTable {
    let mut columns = vec![
        Column::text("col.bolt"),
        Column::number("col.fem_preload", "N", 0),
        Column::number("col.fem_force", "N", 0),
        Column::number("col.fem_added", "N", 1),
    ];
    columns.push(Column::number("col.fem_bending", "N mm", 1));
    columns.push(Column::number("col.fem_bending_mid", "N mm", 1));
    columns.push(Column::number("col.fem_bending_preload", "N mm", 1));
    columns.push(Column::number("col.fem_shear", "N", 1));
    columns.push(Column::number("col.fem_plate_relief", "N", 0));
    columns.push(Column::number("col.fem_residual_clamp", "N", 0));
    columns.push(Column::number("col.fem_slip", "", 2));
    columns.push(Column::text("col.fem_highest"));
    let marked = highest(joint, analysis);
    let row = |(index, bolt): (usize, &bjc_fem::result::BoltResult)| {
        let mut cells = vec![
            Cell::text(&bolt.name),
            Cell::Number(bolt.preload),
            Cell::Number(bolt.force),
            Cell::Number(bolt.added),
        ];
        cells.push(Cell::Number(bolt.bending));
        cells.push(Cell::Number(bolt.bending_mid));
        cells.push(Cell::Number(bolt.bending_preload));
        cells.push(Cell::Number(bolt.shear));
        cells.push(Cell::Number(bolt.plate_relief));
        cells.push(Cell::Number(bolt.residual_clamp));
        // Without a transverse load there is no safety to show.
        cells.push(if bolt.slip.safety.is_finite() {
            Cell::Number(bolt.slip.safety)
        } else {
            Cell::text("")
        });
        cells.push(if marked.contains(&index) {
            Cell::Label("verdict.highest")
        } else {
            Cell::text("")
        });
        cells
    };
    let rows = analysis.bolts.iter().enumerate().map(row).collect();
    table("table.fem_bolts", columns, rows)
}

/// Rows of quantity, value and unit, like the tables of the resultant.
fn quantity_table(title: &'static str, decimals: usize, rows: Vec<Vec<Cell>>) -> ResultTable {
    let columns = vec![
        Column::text("col.quantity"),
        Column::number("col.value", "", decimals),
        Column::text("col.unit"),
    ];
    table(title, columns, rows)
}

fn quantity(key: &'static str, value: f64, unit: &str) -> Vec<Cell> {
    vec![Cell::Label(key), Cell::Number(value), Cell::text(unit)]
}

fn interface_table(joint: &Joint, face: &InterfaceResult) -> ResultTable {
    let name = |index: usize| {
        joint
            .bodies
            .get(index)
            .map_or("", |body| body.name.as_str())
    };
    let bodies = format!("{} / {}", name(face.bodies[0]), name(face.bodies[1]));
    let rows = vec![
        vec![
            Cell::Label("fem.face_bodies"),
            Cell::Text(bodies),
            Cell::text(""),
        ],
        quantity("fem.face_clamp_preload", face.clamp_preload, "N"),
        quantity("fem.face_clamp", face.clamp, "N"),
        quantity(
            "fem.face_open_preload",
            PERCENT * face.open_share_preload,
            "%",
        ),
        quantity("fem.face_open", PERCENT * face.open_share, "%"),
        quantity("fem.face_friction", face.friction_force, "N"),
        quantity("fem.face_pressure", face.pressure_max, "MPa"),
    ];
    quantity_table("table.fem_interface", 1, rows)
}

/// Resiliences of one fastener type: the bolt as modelled and the parts
/// as the model yields them, each beside the value of VDI 2230 Blatt 1;
/// then the load introduction factor n of the model beside that of the
/// verification (see `fem_introduction`).
fn type_table(joint: &Joint, analysis: &Analysis, kind: &TypeResult) -> ResultTable {
    let row =
        |key: &'static str, value: f64| quantity(key, RESILIENCE_SCALE * value, UNIT_RESILIENCE);
    let mut rows = vec![
        row("fem.bolt_model", kind.bolt_model),
        row("fem.bolt_guideline", kind.bolt_guideline),
        row("fem.parts_model", kind.parts_model),
        row("fem.parts_guideline", kind.parts_guideline),
    ];
    let keys = ["fem.introduction_model", "fem.introduction_check"];
    let factors = crate::fem_introduction::factors(joint, analysis, kind.fastener);
    for (key, factor) in keys.into_iter().zip(factors.into_iter().flatten()) {
        rows.push(match factor {
            Some(factor) => quantity(key, factor, ""),
            None => vec![
                Cell::Label(key),
                Cell::Label("compare.spread"),
                Cell::text(""),
            ],
        });
    }
    let name = joint.fasteners.get(kind.fastener);
    let name = name.map_or("", |fastener| fastener.name.as_str());
    quantity_table("table.fem_resilience", 3, rows).about(name)
}

fn model_table(analysis: &Analysis) -> ResultTable {
    let sizes = &analysis.sizes;
    let row = |key: &'static str, value: usize| vec![Cell::Label(key), Cell::Number(value as f64)];
    let rows = vec![
        row("fem.size_nodes", sizes.nodes),
        row("fem.size_elements", sizes.elements),
        row("fem.size_unknowns", sizes.unknowns),
        row("fem.size_pairs", sizes.pairs),
        row("fem.size_pairs_bolt", sizes.pairs_per_bolt),
        row("fem.size_rounds_preload", sizes.rounds[0]),
        row("fem.size_rounds_load", sizes.rounds[1]),
        row("fem.size_threads", sizes.threads),
    ];
    let columns = vec![
        Column::text("col.quantity"),
        Column::number("col.value", "", 0),
    ];
    table("table.fem_model", columns, rows)
}

/// The calculation time and its parts; the factorisations are part of the
/// contact rounds.
fn time_table(analysis: &Analysis) -> ResultTable {
    let sizes = &analysis.sizes;
    let before = sizes.mesh_seconds + sizes.assemble_seconds;
    let rounds = (sizes.total_seconds - before).max(0.0);
    let rows = vec![
        quantity("fem.time_total", sizes.total_seconds, "s"),
        quantity("fem.time_mesh", sizes.mesh_seconds, "s"),
        quantity("fem.time_assemble", sizes.assemble_seconds, "s"),
        quantity("fem.time_rounds", rounds, "s"),
        quantity("fem.time_factor", sizes.factor_seconds, "s"),
    ];
    quantity_table("table.fem_time", 1, rows)
}

/// The tables of one result, in the order of window and report.
pub fn tables(joint: &Joint, analysis: &Analysis) -> Vec<ResultTable> {
    let mut tables = vec![bolt_table(joint, analysis)];
    tables.extend(crate::fem_shares::table(joint, analysis));
    tables.extend(fem_compare::table(joint, analysis));
    let faces = analysis.interfaces.iter();
    tables.extend(faces.map(|face| interface_table(joint, face)));
    let seals = analysis.seals.iter();
    tables.extend(seals.map(|seal| crate::fem_seal_table::seal_table(joint, seal)));
    let kinds = analysis.types.iter();
    tables.extend(kinds.map(|kind| type_table(joint, analysis, kind)));
    tables.push(model_table(analysis));
    tables.push(time_table(analysis));
    tables
}
