// BoltJointCheck - crates/bjc-app/tests/fem_verify.rs
// The method of the load distribution and the verification with the loads of the FE result.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use bjc_app::fem_verify::{highest, supplied, tables};
use bjc_app::i18n::tr;
use bjc_app::report::{self, Block, Meta};
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_app::verdict::{self, Outcome};
use bjc_app::verified::{check_tables, control_only, control_tables, judged};
use bjc_core::calc::CalcKind;
use bjc_core::model::Joint;
use bjc_core::table::{Cell, ResultTable};
use bjc_fem::result::{Analysis, BoltResult, PreloadSource, SlipAt, TypeResult};
use bjc_fem::{Finding, Stop};
use fem_common::{enabled, quick, settle};

const PRELOAD: f64 = 10_000.0;
const STEP: f64 = 100.0;

/// A result with one bolt per bolt of the joint; the additional force
/// grows with the index, so the last bolt is the highest loaded one.
fn typed(joint: &Joint, stop: &Stop) -> Result<Analysis, Finding> {
    let mut analysis = quick(joint, stop)?;
    let bolt = |(index, bolt): (usize, &bjc_core::model::Bolt)| {
        let added = STEP * (index as f64 + 1.0);
        BoltResult {
            name: bolt.name.clone(),
            fastener: bolt.fastener,
            preload: PRELOAD,
            force: PRELOAD + added,
            added,
            bending: 0.0,
            bending_mid: 0.0,
            bending_preload: 0.0,
            shear: 0.0,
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
    analysis.bolts = joint.bolts().iter().enumerate().map(bolt).collect();
    analysis.types = vec![TypeResult {
        fastener: 0,
        preload: PRELOAD,
        source: PreloadSource::Smallest,
        bolt_model: 1e-6,
        bolt_guideline: 1e-6,
        parts_model: 1e-6,
        parts_guideline: 1e-6,
    }];
    Ok(analysis)
}

fn headings(session: &Session) -> Vec<String> {
    let meta = Meta {
        file: None,
        date: "09.12.2026 05:00".to_string(),
    };
    let blocks = report::blocks(session, &meta).expect("blocks");
    let heading = |block: &Block| match block {
        Block::Heading(text) => Some(text.clone()),
        _ => None,
    };
    blocks.iter().filter_map(heading).collect()
}

fn place(headings: &[String], key: &'static str) -> Option<usize> {
    headings.iter().position(|text| text == tr(key))
}

fn fem_session() -> Session {
    let mut session = Session::default();
    session.fem = enabled(typed);
    session.confirm();
    settle(&mut session.fem);
    session
}

#[test]
fn the_last_bolt_of_the_type_is_the_highest_loaded_one() {
    let joint = Joint::example();
    let analysis = typed(&joint, &Stop::default()).unwrap();
    let count = joint.bolts().len();
    assert_eq!(highest(&joint, &analysis), vec![count - 1]);
    let loads = supplied(&joint, &analysis);
    assert_eq!(loads.len(), 1);
    assert_eq!(loads[0].1.forces.len(), count);
    assert_eq!(loads[0].1.clamp, analysis.interfaces[0].clamp);
}

#[test]
fn the_verification_takes_the_loads_of_the_model() {
    let joint = Joint::example();
    let analysis = typed(&joint, &Stop::default()).unwrap();
    let found = tables(&joint, &analysis).unwrap();
    assert_eq!(found[0].title, "table.checks");
    assert!(found.iter().any(|table| table.title == "table.supplied"));
}

#[test]
fn the_fem_method_replaces_the_model_calculation_in_runs_and_report() {
    let session = fem_session();
    let runs = &session.checked().unwrap().runs;
    assert!(runs.iter().all(|run| run.kind == CalcKind::BeddedBeam));
    let found = headings(&session);
    assert_eq!(place(&found, "calc.rigid"), None);
    let distribution = place(&found, "calc.fem").expect("load distribution");
    let verification = place(&found, "calc.single").expect("verification");
    assert!(distribution < verification);
}

#[test]
fn the_model_method_runs_rigid_body_mechanics_and_the_verification() {
    let mut session = Session::default();
    for selection in &mut session.selections {
        selection.enabled = selection.kind == CalcKind::SingleBolt;
    }
    session.confirm();
    let kinds: Vec<CalcKind> = session
        .checked()
        .unwrap()
        .runs
        .iter()
        .map(|run| run.kind)
        .collect();
    assert_eq!(kinds, vec![CalcKind::RigidBody, CalcKind::SingleBolt]);
    let found = headings(&session);
    assert_eq!(place(&found, "calc.fem"), None);
    assert!(place(&found, "calc.rigid") < place(&found, "calc.single"));
}

#[test]
fn without_the_verification_the_fem_method_shows_the_distribution_alone() {
    let mut session = Session::default();
    for selection in &mut session.selections {
        selection.enabled = false;
    }
    session.fem = enabled(typed);
    session.confirm();
    settle(&mut session.fem);
    let found = headings(&session);
    assert!(place(&found, "calc.fem").is_some());
    assert_eq!(place(&found, "calc.single"), None);
}

/// The heads of the first table of the report, the safeties.
fn safety_heads(session: &Session) -> Vec<String> {
    let meta = Meta {
        file: None,
        date: "09.12.2026 05:00".to_string(),
    };
    let blocks = report::blocks(session, &meta).expect("blocks");
    let table = |block: &Block| match block {
        Block::Table(table) => Some(table.head.clone()),
        _ => None,
    };
    blocks.iter().find_map(table).expect("a table")
}

#[test]
fn the_control_stands_beside_the_loads_of_the_model() {
    let heads = safety_heads(&fem_session());
    assert!(heads.iter().any(|head| head == tr("report.control")));
    assert!(!heads.iter().any(|head| head == tr("col.basis")));
}

#[test]
fn without_a_control_every_check_names_its_ground() {
    let mut session = Session::default();
    session.show_sample(&samples::COUNTERSUNK).expect("sample");
    session.fem = enabled(typed);
    session.confirm();
    settle(&mut session.fem);
    let heads = safety_heads(&session);
    assert!(heads.iter().any(|head| head == tr("col.basis")));
    assert!(!heads.iter().any(|head| head == tr("report.control")));
}

/// The example after Annex B5 with the loads of `typed`, whose interface
/// opens under the load.
fn eccentric_session() -> Session {
    let mut session = Session::default();
    session
        .show_sample(&samples::CYLINDER_COVER)
        .expect("sample");
    session.fem = enabled(typed);
    session.confirm();
    settle(&mut session.fem);
    session
}

#[test]
fn no_check_of_either_way_goes_missing() {
    let session = eccentric_session();
    let checked = session.checked().expect("checked");
    let found = check_tables(&session, checked);
    let only = control_only(checked, &found);
    let judged_keys = |tables: &[ResultTable]| -> Vec<Cell> {
        let rows = tables.iter().flat_map(|table| &table.rows);
        let checks = rows.filter(|row| judged(row));
        checks.map(|row| row[1].clone()).collect()
    };
    let mut shown = judged_keys(&found);
    shown.extend(judged_keys(&only));
    let control = control_tables(&session.joint).expect("control");
    for check in judged_keys(&control) {
        assert!(shown.contains(&check), "{check:?}");
    }
    assert!(shown.contains(&Cell::Label("sym.opening_ratio")));
    assert!(shown.contains(&Cell::Label("sym.opened_share")));
}

#[test]
fn an_interface_that_opens_under_the_load_takes_the_green() {
    let session = eccentric_session();
    let checked = session.checked().expect("checked");
    let tables = check_tables(&session, checked);
    let mut rows = tables.iter().flat_map(|table| &table.rows);
    let opened = rows.find(|row| row[1] == Cell::Label("sym.opened_share"));
    let row = opened.expect("a check of the opening");
    assert!(row.contains(&Cell::Label("verdict.partly_open")));
    let found = verdict::of(&session, checked).expect("verdict");
    assert_ne!(found.outcome, Outcome::Passed);
}
