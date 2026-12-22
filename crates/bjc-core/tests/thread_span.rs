// BoltJointCheck - crates/bjc-core/tests/thread_span.rs
// Tests of the verification values with the stress diameter in the free thread.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The verification keeps d_3; the values with d_S stand next to it for
//! information. Example B5 of VDI 2230 Blatt 1 is eccentric; a stiffer free
//! thread draws more bending into the bolt.

use bjc_core::calc::single::supplied::Supplied;
use bjc_core::calc::single::{supplied_tables, tables, verify, verify_supplied};
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_core::table::{Cell, ResultTable};

const SAMPLE: &str = include_str!("../../../samples/vdi-2230-1-b5.bjc");

fn cover() -> Joint {
    Project::from_text(SAMPLE).expect("sample").joint
}

fn has_row(tables: &[ResultTable], key: &'static str) -> bool {
    let rows = tables.iter().flat_map(|table| &table.rows);
    rows.flatten().any(|cell| *cell == Cell::Label(key))
}

#[test]
fn eccentric_bolt_with_stress_diameter_bends_more() {
    let joint = cover();
    let found = verify(&joint).expect("verification");
    let variant = found.span.as_ref().expect("values with d_S");
    let [stress, other] = [&found, variant].map(|result| result.eccentric.unwrap().stress(1.0));
    println!("sigma_SAb per F_A: d_3 {stress:.4e}, d_S {other:.4e}");
    assert!(other > stress);
    assert!(variant.resilience.bolt < found.resilience.bolt);
    let shown = tables(&joint).expect("tables");
    assert!(has_row(&shown, "sym.added_thread"));
    assert!(has_row(&shown, "sym.fatigue_thread"));
    assert!(has_row(&shown, "verdict.information"));
}

#[test]
fn model_loads_with_stress_diameter_stand_beside_the_verification() {
    let joint = cover();
    let count = joint
        .bolts()
        .iter()
        .filter(|bolt| bolt.fastener == 0)
        .count();
    let plain = Supplied {
        preload: 30_000.0,
        forces: vec![800.0; count],
        moments: vec![20_000.0; count],
        clamp: 50_000.0,
        stress_thread: None,
        lower: None,
        lower_thread: None,
        clamps: None,
        opened: Some(0.0),
        shears: None,
    };
    let without = verify_supplied(&joint, 0, &plain).expect("verification");
    assert!(without.span.is_none());
    let mut loads = plain.clone();
    loads.stress_thread = Some([vec![850.0; count], vec![30_000.0; count]]);
    let found = verify_supplied(&joint, 0, &loads).expect("verification");
    assert_eq!(found.checks, without.checks);
    let variant = found.span.as_ref().expect("values with d_S");
    let [taken, other] = [&found, variant].map(|result| result.taken.unwrap());
    assert!(other.bending_stress > taken.bending_stress);
    assert!(other.stress > taken.stress);
    let shown = supplied_tables(&joint, &[(0, loads)]).expect("tables");
    assert!(has_row(&shown, "sym.bending_thread"));
    assert!(has_row(&shown, "sym.added_thread"));
    let none = supplied_tables(&joint, &[(0, plain)]).expect("tables");
    assert!(!has_row(&none, "verdict.information"));
}

#[test]
fn the_lower_state_with_stress_diameter_gives_the_fatigue_safety() {
    let mut joint = cover();
    joint.assembly.load_ratio = 0.5;
    let count = joint
        .bolts()
        .iter()
        .filter(|bolt| bolt.fastener == 0)
        .count();
    let loads = Supplied {
        preload: 30_000.0,
        forces: vec![800.0; count],
        moments: vec![20_000.0; count],
        clamp: 50_000.0,
        stress_thread: Some([vec![850.0; count], vec![30_000.0; count]]),
        lower: Some([vec![400.0; count], vec![10_000.0; count]]),
        lower_thread: None,
        clamps: None,
        opened: Some(0.0),
        shears: None,
    };
    let without = supplied_tables(&joint, &[(0, loads.clone())]).expect("tables");
    assert!(!has_row(&without, "sym.fatigue_thread"));
    let mut both = loads;
    both.lower_thread = Some([vec![425.0; count], vec![15_000.0; count]]);
    let found = verify_supplied(&joint, 0, &both).expect("verification");
    let variant = found.span.as_ref().expect("values with d_S");
    assert!(variant.taken.unwrap().fatigue);
    assert!(variant.checks.fatigue_safety.is_some());
    let shown = supplied_tables(&joint, &[(0, both)]).expect("tables");
    assert!(has_row(&shown, "sym.fatigue_thread"));
}
