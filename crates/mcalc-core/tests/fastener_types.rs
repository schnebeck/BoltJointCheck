// MCalc - crates/mcalc-core/tests/fastener_types.rs
// Tests of joints with more than one fastener type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use mcalc_core::assembly::StrengthClass;
use mcalc_core::calc::single::{tables, verify, verify_all};
use mcalc_core::calc::{CalcError, CalcKind};
use mcalc_core::fastener::Fastener;
use mcalc_core::model::Joint;
use mcalc_core::table::{Cell, ResultTable};

/// A second type of the nominal diameter of the example: fine thread,
/// class 10.9, tightened more exactly.
fn fine_type() -> Fastener {
    Fastener {
        name: "M12x1,5".to_string(),
        pitch: 1.5,
        strength: StrengthClass::Class109,
        tightening_factor: 1.4,
        ..Fastener::example()
    }
}

/// The example joint with the bolts S3 and S4 of the fine type.
fn two_types() -> Joint {
    let mut joint = Joint::example();
    joint.fasteners.push(fine_type());
    joint.patterns[2].fastener = 1;
    joint.patterns[3].fastener = 1;
    joint
}

fn governing_bolt(table: &ResultTable) -> String {
    let named = |row: &&Vec<Cell>| row[0] == Cell::Label("sym.governing_bolt");
    match table.rows.iter().find(named).map(|row| &row[1]) {
        Some(Cell::Text(name)) => name.clone(),
        other => panic!("no governing bolt: {other:?}"),
    }
}

#[test]
fn every_type_in_use_has_its_own_verification() {
    let mixed = two_types();
    let found = verify_all(&mixed).unwrap();
    assert_eq!(found.len(), 2);
    for (kind, result) in found.iter().enumerate() {
        // The same joint with all bolts of this type.
        let mut uniform = mixed.clone();
        for pattern in &mut uniform.patterns {
            pattern.fastener = kind;
        }
        let whole = verify(&uniform).unwrap();
        assert_eq!(result.fastener, kind);
        assert_eq!(result.resilience, whole.resilience);
        assert_eq!(result.preload.permitted, whole.preload.permitted);
        assert_eq!(result.preload.torque, whole.preload.torque);
        let of_kind = |index: &usize| mixed.patterns[*index].fastener == kind;
        let own: Vec<_> = (0..4)
            .filter(of_kind)
            .map(|index| whole.preload.demands[index])
            .collect();
        assert_eq!(result.preload.demands, own);
        let largest = own.iter().map(|demand| demand.preload_min);
        assert_eq!(
            result.preload.required_min,
            largest.fold(f64::MIN, f64::max)
        );
    }
    assert!(found[1].preload.permitted > found[0].preload.permitted);
}

#[test]
fn the_tables_of_several_types_name_their_type_and_governing_bolt() {
    let mixed = two_types();
    let found = tables(&mixed).unwrap();
    let single = tables(&Joint::example()).unwrap();
    assert!(single.iter().all(|table| table.subject.is_empty()));
    assert_eq!(found.len(), 2 * single.len());
    let (first, second) = found.split_at(single.len());
    assert!(first.iter().all(|table| table.subject == "M12"));
    assert!(second.iter().all(|table| table.subject == "M12x1,5"));
    let preload = |tables: &[ResultTable]| {
        let named = |table: &&ResultTable| table.title == "table.preload";
        governing_bolt(tables.iter().find(named).expect("preload table"))
    };
    assert!(["S1", "S2"].contains(&preload(first).as_str()));
    assert!(["S3", "S4"].contains(&preload(second).as_str()));
    let demands = second.last().expect("demands");
    assert_eq!(demands.rows.len(), 2);
    assert_eq!(demands.rows[0][0], Cell::text("S3"));
}

#[test]
fn an_unused_type_has_no_verification() {
    let mut joint = Joint::example();
    joint.fasteners.insert(0, fine_type());
    for pattern in &mut joint.patterns {
        pattern.fastener = 1;
    }
    let found = verify_all(&joint).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].fastener, 1);
    let plain = verify(&Joint::example()).unwrap();
    assert_eq!(found[0].preload, plain.preload);
    assert_eq!(found[0].checks, plain.checks);
}

#[test]
fn removing_a_type_links_its_patterns_to_the_first_type() {
    let mut joint = two_types();
    let mut third = Fastener::example();
    third.name = "M12 long".to_string();
    joint.fasteners.push(third);
    joint.patterns[0].fastener = 2;
    assert!(joint.remove_fastener(1));
    let linked: Vec<usize> = joint.patterns.iter().map(|row| row.fastener).collect();
    assert_eq!(linked, [1, 0, 0, 0]);
    let names: Vec<&str> = joint
        .fasteners
        .iter()
        .map(|kind| kind.name.as_str())
        .collect();
    assert_eq!(names, ["M12", "M12 long"]);
    assert!(!joint.remove_fastener(2));
    assert!(joint.remove_fastener(0));
    assert!(joint.patterns.iter().all(|row| row.fastener == 0));
    assert!(!joint.remove_fastener(0));
    assert_eq!(joint.fasteners.len(), 1);
}

#[test]
fn a_copy_of_a_type_gets_a_name_of_its_own() {
    let mut joint = Joint::example();
    assert_eq!(joint.copy_fastener(0), Some(1));
    assert_eq!(joint.copy_fastener(0), Some(2));
    assert_eq!(joint.copy_fastener(5), None);
    let names: Vec<&str> = joint
        .fasteners
        .iter()
        .map(|kind| kind.name.as_str())
        .collect();
    assert_eq!(names, ["M12", "M12 (2)", "M12 (3)"]);
    let same = Fastener {
        name: "M12".to_string(),
        ..joint.fasteners[2].clone()
    };
    assert_eq!(same, joint.fasteners[0]);
    assert_eq!(Joint::default().fasteners.len(), 1);
}

#[test]
fn unequal_nominal_diameters_have_no_load_distribution() {
    let mut joint = two_types();
    joint.fasteners[1].diameter = 10.0;
    for kind in [CalcKind::RigidBody, CalcKind::SingleBolt] {
        assert_eq!(kind.run(&joint).unwrap_err(), CalcError::MixedDiameters);
    }
}

#[test]
fn a_pattern_without_its_type_is_named() {
    let mut joint = Joint::example();
    joint.patterns[0].fastener = 4;
    assert_eq!(verify_all(&joint).unwrap_err(), CalcError::NoFastener);
}

#[test]
fn a_bedded_row_needs_one_type() {
    let mut joint = Joint::example_row();
    assert!(CalcKind::BeddedBeam.run(&joint).is_ok());
    let single = joint.patterns[0].singles();
    joint.patterns = single;
    joint.fasteners.push(fine_type());
    joint.patterns[3].fastener = 1;
    let failure = CalcKind::BeddedBeam.run(&joint).unwrap_err();
    assert_eq!(failure, CalcError::MixedFasteners);
}
