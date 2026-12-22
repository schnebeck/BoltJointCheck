// BoltJointCheck - crates/bjc-app/src/report/hot_bodies.rs
// Tables of the bodies at their operating temperature.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::hot_body::is_hot;
use bjc_core::model::{Body, ROOM_TEMPERATURE};

use super::content::TextTable;
use super::inputs::table;
use crate::i18n::tr;
use crate::markup;
use crate::texts::{plain_number as number, with_unit};

/// E_PT of every body away from room temperature or with an own value,
/// marked when it is the own one.
pub(super) fn moduli(bodies: &[Body]) -> Option<TextTable> {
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
pub(super) fn strengths(bodies: &[Body]) -> Option<TextTable> {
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
        let missing = || tr("report.no_control").to_string();
        cells.extend(known.map(|value| value.map_or_else(missing, number)));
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
