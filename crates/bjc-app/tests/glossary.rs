// BoltJointCheck - crates/bjc-app/tests/glossary.rs
// Every symbol of a result table carries an explanation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::glossary::{self, Gloss, QUANTITY_COLUMN, STEP_COLUMN};
use bjc_app::i18n;
use bjc_app::samples;
use bjc_app::{fem_tables, fem_verify};
use bjc_core::model::Joint;
use bjc_core::table::{Cell, ResultTable};
use bjc_fem::result::{
    Analysis, BoltResult, InterfaceResult, PreloadSource, SealResult, Sizes, Sliding, SlipAt,
    TypeResult,
};
use bjc_fem::BoltMode;

const PRELOAD: f64 = 10_000.0;

/// A finite element result with one bolt per bolt of the joint.
fn analysis(joint: &Joint) -> Analysis {
    let bolt = |(index, bolt): (usize, &bjc_core::model::Bolt)| {
        let added = 100.0 * (index as f64 + 1.0);
        BoltResult {
            name: bolt.name.clone(),
            fastener: bolt.fastener,
            preload: PRELOAD,
            force: PRELOAD + added,
            added,
            bending: 500.0,
            bending_mid: 500.0,
            bending_preload: 0.0,
            shear: 20.0,
            residual_clamp: 5000.0,
            plate_relief: 100.0,
            interface_shear: 50.0,
            interface_torque: 0.0,
            torsion: 0.0,
            slip: SlipAt {
                friction_clamp: 500.0,
                residual: 5000.0,
                safety: 10.0,
            },
        }
    };
    let face = InterfaceResult {
        bodies: [0, 1],
        clamp: 9_000.0,
        open_share: 0.4,
        pressure_max: 80.0,
        friction_force: 150.0,
        clamp_preload: 10_000.0,
        open_share_preload: 0.0,
        opened_share: 0.4,
    };
    let kind = TypeResult {
        fastener: 0,
        preload: PRELOAD,
        source: PreloadSource::Smallest,
        bolt_model: 6.8e-6,
        bolt_guideline: 6.8e-6,
        parts_model: 1.2e-6,
        parts_guideline: 1.5e-6,
    };
    Analysis {
        mode: BoltMode::Guideline,
        sliding: Sliding::Followed,
        friction: 0.1,
        bolts: joint.bolts().iter().enumerate().map(bolt).collect(),
        interfaces: vec![face],
        types: vec![kind],
        rings: Vec::new(),
        sizes: Sizes::default(),
        span: None,
        lower: None,
        wedges: Vec::new(),
        surface: Default::default(),
        balance: None,
        seals: vec![SealResult {
            body: 0,
            force: [1500.0, 1400.0],
            line: [2.6, 2.4],
            squeeze: [Some(0.23), Some(0.2)],
            installed: Some([0.235, 0.17]),
            follows: true,
        }],
    }
}

/// The result tables of every sample and of a finite element result.
fn all_tables() -> Vec<ResultTable> {
    let mut found = Vec::new();
    // The calculations run directly: a session would distribute the loads
    // of a joint outside the model calculation with the FE calculation.
    for sample in samples::ALL {
        let project = sample.project().expect("sample");
        for kind in &project.calculations {
            found.extend(kind.run(&project.joint).expect("calculation"));
        }
    }
    let joint = Joint::example();
    let result = analysis(&joint);
    found.extend(fem_tables::tables(&joint, &result));
    found.extend(fem_verify::tables(&joint, &result).expect("verification"));
    found
}

fn name(cell: &Cell) -> String {
    match cell {
        Cell::Text(text) => text.clone(),
        Cell::Label(key) => key.to_string(),
        Cell::Number(value) | Cell::AtLeast(value) | Cell::AtMost(value) => value.to_string(),
    }
}

#[test]
fn every_head_and_every_quantity_of_a_result_is_classified() {
    let tables = all_tables();
    assert!(tables.len() > 15, "too few tables: {}", tables.len());
    let mut missing = Vec::new();
    for table in &tables {
        for (index, column) in table.columns.iter().enumerate() {
            if glossary::of_key(column.key).is_none() {
                missing.push(format!("{}: head {}", table.title, column.key));
            }
            if column.key != QUANTITY_COLUMN && column.key != STEP_COLUMN {
                continue;
            }
            for row in &table.rows {
                if glossary::of_cell(&row[index]).is_none() {
                    missing.push(format!("{}: {}", table.title, name(&row[index])));
                }
            }
        }
    }
    assert!(missing.is_empty(), "without explanation: {missing:?}");
}

#[test]
fn every_symbol_of_the_text_file_is_classified() {
    let texts = i18n::texts(i18n::FALLBACK).expect("language");
    let symbols: Vec<&String> = texts
        .keys()
        .filter(|key| key.starts_with("col.") || key.starts_with("sym."))
        .collect();
    assert!(symbols.len() > 80, "too few symbols: {}", symbols.len());
    let missing: Vec<&&String> = symbols
        .iter()
        .filter(|key| glossary::of_key(key).is_none())
        .collect();
    assert!(missing.is_empty(), "not classified: {missing:?}");
}

#[test]
fn every_explanation_has_a_text() {
    for code in i18n::codes() {
        let texts = i18n::texts(code).expect("language");
        let keys = texts.keys().filter(|key| !key.starts_with("glossary."));
        for key in keys {
            if let Some(Gloss::Explained(entry)) = glossary::of_key(key) {
                let text = texts.get(entry).map(String::as_str).unwrap_or("");
                assert!(text.len() > 20, "{code}: {key}: {entry} is empty");
            }
        }
    }
    for step in 2..=13 {
        let gloss = glossary::of_text(&format!("R{step}"));
        assert!(matches!(gloss, Some(Gloss::Explained(_))), "R{step}");
    }
}

#[test]
fn a_symbol_reads_the_same_in_every_table() {
    let pairs = [
        ("col.fem_added", "sym.added_force"),
        ("col.fem_preload", "sym.model_preload"),
        ("col.preload_min", "sym.preload_min"),
        ("col.slip_safety", "sym.slip_safety"),
        ("col.pressure_safety", "sym.pressure_safety"),
        ("sym.parts_resilience", "fem.parts_guideline"),
    ];
    for (first, second) in pairs {
        assert_eq!(glossary::of_key(first), glossary::of_key(second));
    }
    assert_eq!(glossary::of_key("col.bolt"), Some(Gloss::Plain));
    assert_eq!(glossary::of_key("col.unknown"), None);
}

#[test]
fn values_carry_no_explanation() {
    let table = &all_tables()[0];
    let value = table
        .columns
        .iter()
        .position(|column| column.key != QUANTITY_COLUMN && column.key != STEP_COLUMN)
        .expect("a value column");
    let column = &table.columns[value];
    assert_eq!(glossary::of_entry(column, &Cell::text("R8")), None);
}
