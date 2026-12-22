// BoltJointCheck - crates/bjc-app/tests/fem_texts.rs
// Tests for the tables, notes and messages of the finite element calculation.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::fem_messages::{finding_text, notes};
use bjc_app::fem_tables::tables;
use bjc_core::model::Joint;
use bjc_core::table::Cell;
use bjc_fem::mesh::CutRing;
use bjc_fem::result::{
    Analysis, BoltResult, InterfaceResult, PreloadSource, Sizes, SlipAt, TypeResult,
};
use bjc_fem::thread_span::ThreadSpan;
use bjc_fem::{BoltMode, Finding, Sliding};

/// A result of one bolt with the safety against slipping `slip` whose
/// interface took shear as `state` says.
fn analysis(slip: f64, state: Sliding) -> Analysis {
    let bolt = BoltResult {
        name: "S1".to_string(),
        fastener: 0,
        preload: 10_000.0,
        force: 10_400.0,
        added: 400.0,
        bending: 700.0,
        bending_mid: 700.0,
        bending_preload: 0.0,
        shear: 20.0,
        residual_clamp: 5000.0,
        plate_relief: 100.0,
        interface_shear: 50.0,
        interface_torque: 0.0,
        torsion: 0.0,
        slip: SlipAt {
            friction_clamp: 5000.0 / slip,
            residual: 5000.0,
            safety: slip,
        },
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
        preload: 10_000.0,
        source: PreloadSource::Given,
        bolt_model: 6.8e-6,
        bolt_guideline: 6.8e-6,
        parts_model: 1.2e-6,
        parts_guideline: 1.5e-6,
    };
    Analysis {
        mode: BoltMode::Guideline,
        sliding: state,
        friction: 0.1,
        bolts: vec![bolt],
        interfaces: vec![face],
        types: vec![kind],
        rings: Vec::new(),
        sizes: Sizes::default(),
        span: None,
        lower: None,
        wedges: Vec::new(),
        surface: Default::default(),
        balance: None,
        seals: Vec::new(),
    }
}

#[test]
fn notes_name_changed_rings_and_joined_outlines() {
    let joint = Joint::example();
    let mut analysis = analysis(2.0, Sliding::Followed);
    let before = notes(&joint, &analysis).len();
    let head = CutRing {
        bolt: 0,
        nut: false,
        share: 0.871,
    };
    analysis.rings = vec![head];
    analysis.sizes.welded = 0.25;
    analysis.sizes.nodes = 31_500;
    analysis.sizes.above = Some(24_000);
    let notes = notes(&joint, &analysis);
    assert_eq!(notes.len(), before + 3);
    let above = notes.iter().find(|note| note.text.contains("31500 Knoten"));
    assert!(above.is_some_and(|note| note.warning && note.text.contains("24000")));
    let ring = notes
        .iter()
        .find(|note| note.text.contains("S1 (87\u{202f}%)"));
    assert!(ring.is_some_and(|note| note.warning));
    assert!(notes
        .iter()
        .any(|note| note.text.contains("0,25\u{202f}mm")));
}

#[test]
fn tables_and_notes_carry_the_result() {
    let joint = Joint::example();
    let analysis = analysis(0.9, Sliding::Unsettled);
    let found = tables(&joint, &analysis);
    assert_eq!(found.len(), 5, "bolts, interface, type, model, time");
    assert_eq!(found[0].rows.len(), 1);
    assert_eq!(found[2].subject, joint.fasteners[0].name);
    let notes = notes(&joint, &analysis);
    let warnings: Vec<&str> = notes
        .iter()
        .filter(|note| note.warning)
        .map(|note| note.text.as_str())
        .collect();
    assert_eq!(
        warnings.len(),
        2,
        "sliding did not settle, a bolt below the friction limit"
    );
    assert!(warnings[1].contains("0,90"), "{}", warnings[1]);
    assert!(warnings[1].contains("S1"), "{}", warnings[1]);
    assert!(notes.iter().all(|note| !note.text.contains('{')));
    assert!(notes[0].text.contains("10000"), "{}", notes[0].text);
}

#[test]
fn sticking_interface_below_the_limit_carries_no_warning() {
    let found = notes(&Joint::example(), &analysis(1.5, Sliding::Sticking));
    assert!(found.iter().all(|note| !note.warning));
}

#[test]
fn followed_sliding_is_a_note_with_the_friction() {
    let found = notes(&Joint::example(), &analysis(0.9, Sliding::Followed));
    assert!(found.iter().all(|note| !note.warning));
    let named = |note: &&bjc_app::fem_messages::Note| note.text.contains("Coulomb");
    let note = found.iter().find(named).expect("note on sliding");
    assert!(note.text.contains("0,1"), "{}", note.text);
    assert!(!note.text.contains('{'), "{}", note.text);
}

#[test]
fn every_finding_has_words() {
    let findings = [
        Finding::NoBodies,
        Finding::BodySize { body: 0 },
        Finding::BoltSize { bolt: 0 },
        Finding::Countersink { bolt: 0 },
        Finding::Groove { body: 0 },
        Finding::Settings,
        Finding::NodeLimit { nodes: 9, limit: 5 },
        Finding::TimeLimit,
        Finding::Refinement,
        Finding::Triangulation,
        Finding::EmptyBody { body: 0 },
        Finding::Inverted { element: 0 },
        Finding::OpenSurface { body: 0 },
        Finding::HoleCount {
            body: 0,
            expected: 4,
            found: 3,
        },
        Finding::Volume {
            body: 0,
            expected: 2.0,
            found: 1.0,
        },
        Finding::GrooveVolume {
            body: 0,
            groove: 7573.0,
            share: 0.17,
        },
        Finding::BearingArea {
            bolt: 0,
            expected: 2.0,
            found: 1.0,
        },
        Finding::PlanAngle {
            found: 5.0,
            bound: 10.0,
        },
        Finding::Aspect {
            element: 0,
            found: 50.0,
            bound: 40.0,
        },
        Finding::InterfacePair { interface: 0 },
        Finding::Model,
        Finding::Material { material: 0 },
        Finding::SystemLimit {
            unknowns: 9,
            entries: 99,
        },
        Finding::NotHeld,
        Finding::Residual { found: 1e-3 },
        Finding::Internal("detail".to_string()),
        Finding::Setup,
        Finding::Fastener { fastener: 0 },
        Finding::BoltSets { bolt: 0 },
        Finding::Contact { rounds: 40 },
        Finding::Stopped,
        Finding::Duration { seconds: 1800.0 },
    ];
    for finding in &findings {
        let text = finding_text(finding);
        assert!(!text.is_empty(), "{}", finding.name());
        assert!(!text.contains('{'), "{}: {text}", finding.name());
    }
}

#[test]
fn time_table_splits_the_run_into_its_parts() {
    let joint = Joint::example();
    let mut analysis = analysis(0.0, Sliding::Sticking);
    analysis.sizes.mesh_seconds = 1.5;
    analysis.sizes.assemble_seconds = 2.0;
    analysis.sizes.factor_seconds = 30.0;
    analysis.sizes.total_seconds = 40.0;
    analysis.sizes.threads = 8;
    let found = tables(&joint, &analysis);
    let model = &found[3];
    let threads = model.rows.last().map(|row| row[1].clone());
    assert_eq!(threads, Some(Cell::Number(8.0)));
    let time = &found[4];
    assert_eq!(time.title, "table.fem_time");
    let values: Vec<Cell> = time.rows.iter().map(|row| row[1].clone()).collect();
    let expected = [40.0, 1.5, 2.0, 36.5, 30.0].map(Cell::Number);
    assert_eq!(values, expected);
    let notes = notes(&joint, &analysis);
    assert!(notes.iter().all(|note| !note.text.contains("Rechenzeit")));
}

#[test]
fn notes_name_pairs_that_the_values_with_stress_diameter_would_change() {
    let joint = Joint::example();
    let mut analysis = analysis(2.0, Sliding::Followed);
    analysis.sizes.pairs = 1000;
    let before = notes(&joint, &analysis).len();
    let mut span = ThreadSpan {
        added: vec![500.0],
        bending: vec![700.0],
        lower: None,
        changed: 10,
        seconds: 1.0,
    };
    analysis.span = Some(span.clone());
    assert_eq!(notes(&joint, &analysis).len(), before);
    span.changed = 11;
    analysis.span = Some(span);
    let found = notes(&joint, &analysis);
    assert_eq!(found.len(), before + 1);
    assert!(found
        .iter()
        .any(|note| !note.warning && note.text.contains("11 Knotenpaare")));
}
