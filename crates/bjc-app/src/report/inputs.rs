// BoltJointCheck - crates/bjc-app/src/report/inputs.rs
// Input of the joint as tables of the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::JointKind;
use bjc_core::hot_body::is_hot;
use bjc_core::model::{Body, Joint, Layout, Load, ROOM_TEMPERATURE};

use super::content::TextTable;
use super::fasteners;
use super::loading;
use super::patterns;
use crate::i18n::{fill, tr};
use crate::markup;
use crate::texts::{joint_kind_text, plain_number as number, shape_name, with_unit};
use crate::ui::input_materials;

/// Moments are stored in N mm and reported in N m.
const NMM_PER_NM: f64 = 1000.0;
const UNIT_LENGTH: &str = "mm";

fn lengths(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .map(|name| with_unit(name, UNIT_LENGTH))
        .collect()
}

/// Table with a name column followed by columns of numbers; `text_columns`
/// counts the columns of text after the name.
fn table(
    caption: &'static str,
    head: Vec<String>,
    text_columns: usize,
    rows: Vec<Vec<String>>,
) -> TextTable {
    let numeric = (0..head.len()).map(|index| index > text_columns).collect();
    TextTable {
        caption: tr(caption).to_string(),
        head,
        numeric,
        rows,
    }
}

fn bodies(bodies: &[Body]) -> TextTable {
    let mut head = vec![tr("input.name").to_string(), tr("input.shape").to_string()];
    head.extend(lengths(&["a", "b", "x", "z", tr("input.thickness")]));
    let row = |body: &Body| {
        let sizes = [body.size_a, body.size_b, body.x, body.z, body.thickness];
        let mut cells = vec![body.name.clone(), shape_name(body.shape).to_string()];
        cells.extend(sizes.map(number));
        cells
    };
    table("input.bodies", head, 1, bodies.iter().map(row).collect())
}

/// Adjoining structures with their body; none while no body has one.
fn structures(bodies: &[Body]) -> Option<TextTable> {
    let mut head = vec![tr("input.body").to_string()];
    let names = [
        "a",
        "b",
        "x",
        "z",
        tr("input.adjoining_height"),
        tr("input.adjoining_wall"),
    ];
    head.extend(lengths(&names));
    let row = |body: &Body| {
        let part = body.adjoining?;
        let sizes = [part.size_a, part.size_b, part.x, part.z, part.height];
        let mut cells = vec![body.name.clone()];
        cells.extend(sizes.map(number));
        cells.push(part.wall.map_or_else(|| "-".to_string(), number));
        Some(cells)
    };
    let rows: Vec<Vec<String>> = bodies.iter().filter_map(row).collect();
    (!rows.is_empty()).then(|| table("input.adjoining", head, 0, rows))
}

fn materials(bodies: &[Body]) -> TextTable {
    let row = |body: &Body| {
        let material = &body.material;
        let values = [
            material.modulus,
            material.limit_pressure,
            material.tensile_strength,
            material.shear_strength,
            material.proof_stress,
            material.expansion,
            material.poisson,
            body.temperature,
        ];
        let mut cells = vec![body.name.clone(), material.name.clone()];
        cells.extend(values.map(number));
        cells
    };
    let rows = bodies.iter().map(row).collect();
    table("input.materials", input_materials::head(), 1, rows)
}

/// E_PT of every body away from room temperature or with an own value,
/// marked when it is the own one.
fn hot_moduli(bodies: &[Body]) -> Option<TextTable> {
    let head = vec![
        tr("input.name").to_string(),
        with_unit(tr("material.modulus_hot"), "MPa"),
        tr("eccentric.own").to_string(),
    ];
    let warm = |body: &&Body| body.temperature != ROOM_TEMPERATURE || body.modulus_hot.is_some();
    let row = |body: &Body| {
        let own = if body.modulus_hot.is_some() { "x" } else { "" };
        vec![
            body.name.clone(),
            number(body.hot_modulus()),
            own.to_string(),
        ]
    };
    let rows: Vec<Vec<String>> = bodies.iter().filter(warm).map(row).collect();
    (!rows.is_empty()).then(|| table("material.hot_moduli", head, 0, rows))
}

/// Strengths in service of the bodies above room temperature: the stated
/// ones with their origin and R_p0,2 of the standard; a dash for one that
/// is not known.
fn hot_strengths(bodies: &[Body]) -> Option<TextTable> {
    let names = [
        tr("material.limit_hot_sign"),
        tr("material.tensile_hot_sign"),
        tr("material.shear_hot_sign"),
        tr("material.proof_hot_sign"),
    ];
    let mut head = vec![tr("input.name").to_string()];
    head.extend(names.map(|name| with_unit(name, "MPa")));
    head.push(with_unit(tr("material.up_to"), tr("unit.celsius")));
    head.push(tr("material.source").to_string());
    let row = |body: &Body| {
        let [pressure, tensile, shear, _] = body.hot.values();
        let values = [pressure, tensile, shear, body.working_proof_stress()];
        let up_to = body.hot.stated().then_some(body.hot.up_to);
        let known = values.into_iter().chain([up_to]);
        let mut cells = vec![body.name.clone()];
        cells.extend(
            known.map(|value| value.map_or_else(|| tr("report.no_control").to_string(), number)),
        );
        cells.push(markup::literal(&body.hot.source));
        cells
    };
    let hot = bodies.iter().filter(|body| is_hot(body.temperature));
    let rows: Vec<Vec<String>> = hot.map(row).collect();
    let mut found = table("material.hot_strengths", head, 0, rows);
    // The source at the end is text.
    if let Some(last) = found.numeric.last_mut() {
        *last = false;
    }
    (!found.rows.is_empty()).then_some(found)
}

fn loads(loads: &[Load]) -> TextTable {
    let mut head = vec![tr("input.name").to_string()];
    head.extend(lengths(&["x", "y", "z"]));
    head.extend(["F_x", "F_y", "F_z"].map(|name| with_unit(name, "N")));
    head.extend(["M_x", "M_y", "M_z"].map(|name| with_unit(name, "Nm")));
    let row = |load: &Load| {
        let mut cells = vec![load.name.clone()];
        cells.extend(load.point.map(number));
        cells.extend(load.force.map(number));
        cells.extend(load.moment.map(|moment| number(moment / NMM_PER_NM)));
        cells
    };
    table("input.loads", head, 0, loads.iter().map(row).collect())
}

/// The values that hold for the whole joint.
fn assembly(joint: &Joint) -> TextTable {
    let assembly = &joint.assembly;
    let text = |key: &'static str, value: &str| {
        vec![tr(key).to_string(), value.to_string(), String::new()]
    };
    let value = |key: &'static str, value: f64, unit: &str| {
        vec![tr(key).to_string(), number(value), unit.to_string()]
    };
    let mut rows = vec![text(
        "assembly.joint_kind",
        joint_kind_text(assembly.joint_kind),
    )];
    if let (false, Some(body)) = (assembly.has_nut(), joint.bodies.first()) {
        let names = [body.name.as_str(), body.material.name.as_str()];
        let tapped = fill("report.tapped_body", &names);
        rows.push(text("assembly.tapped_body", &tapped));
    }
    rows.extend([
        value(
            "assembly.friction_interface",
            assembly.friction_interface,
            "",
        ),
        value("assembly.interfaces", assembly.interfaces, ""),
        value("assembly.slip_required", assembly.slip_required, ""),
        value("assembly.load_ratio", assembly.load_ratio, ""),
        value(
            "assembly.bedding_height",
            assembly.bedding_height,
            UNIT_LENGTH,
        ),
    ]);
    if assembly.tilt_edge {
        rows.push(text("assembly.tilt_edge", tr("assembly.tilt_edge_on")));
    }
    if assembly.point_symmetric && assembly.joint_kind == JointKind::Through {
        let on = tr("assembly.point_symmetric_on");
        rows.push(text("assembly.point_symmetric", on));
    }
    if assembly.row_shear {
        rows.push(text("assembly.row_shear", tr("assembly.row_shear_on")));
    }
    rows.extend(loading::rows(assembly));
    let head = ["col.quantity", "col.value", "col.unit"].map(|key| tr(key).to_string());
    TextTable {
        caption: tr("input.assembly").to_string(),
        head: head.to_vec(),
        numeric: vec![false, true, false],
        rows,
    }
}

pub fn tables(joint: &Joint) -> Vec<TextTable> {
    let mut tables = vec![bodies(&joint.bodies)];
    tables.extend(structures(&joint.bodies));
    tables.push(materials(&joint.bodies));
    tables.extend(hot_moduli(&joint.bodies));
    tables.extend(hot_strengths(&joint.bodies));
    tables.extend(fasteners::tables(joint));
    tables.extend([patterns::table(joint)]);
    // Single bolts are listed with their places in the table of the patterns.
    if !joint
        .patterns
        .iter()
        .all(|pattern| pattern.layout == Layout::Single)
    {
        tables.push(patterns::places(joint));
    }
    tables.extend([loads(&joint.loads), assembly(joint)]);
    tables
}
