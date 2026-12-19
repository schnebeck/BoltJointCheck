// BoltJointCheck - crates/bjc-app/src/report/loading.rs
// Input rows of the report for the clamp load and the load introduction.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::assembly::Assembly;
use bjc_core::introduction::Introduction;

use crate::i18n::tr;
use crate::texts::{introduction_text, plain_number as number, IntroductionMode};

const UNIT_LENGTH: &str = "mm";

fn text(key: &'static str, value: &str) -> Vec<String> {
    vec![tr(key).to_string(), value.to_string(), String::new()]
}

fn value(key: &'static str, value: f64, unit: &str) -> Vec<String> {
    vec![tr(key).to_string(), number(value), unit.to_string()]
}

/// Rows of the assembly table: required clamp load, kind of the load
/// introduction and the values that belong to this kind.
pub fn rows(assembly: &Assembly) -> Vec<Vec<String>> {
    let mode = IntroductionMode::of(&assembly.introduction);
    let mut rows = vec![
        value("assembly.clamp_load", assembly.clamp_load, "N"),
        text("assembly.introduction", introduction_text(mode)),
    ];
    match assembly.introduction {
        Introduction::RigidModel => {}
        Introduction::Given { factor } => {
            rows.push(value("assembly.introduction_factor", factor, ""));
        }
        Introduction::Table {
            case,
            offset,
            lever,
        } => {
            rows.push(text("assembly.load_case", case.designation()));
            rows.push(value("assembly.introduction_offset", offset, UNIT_LENGTH));
            rows.push(value("assembly.introduction_lever", lever, UNIT_LENGTH));
        }
    }
    rows
}
