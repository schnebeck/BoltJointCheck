// MCalc - crates/mcalc-app/tests/fem_verify.rs
// The method of the load distribution and the verification with the loads of the FE result.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod fem_common;

use fem_common::{enabled, quick, settle};
use mcalc_app::fem_verify::{highest, supplied, tables};
use mcalc_app::i18n::tr;
use mcalc_app::report::{self, Block, Meta};
use mcalc_app::session::Session;
use mcalc_core::calc::CalcKind;
use mcalc_core::model::Joint;
use mcalc_fem::result::{Analysis, BoltResult, PreloadSource, SlipAt, TypeResult};
use mcalc_fem::{Finding, Stop};

const PRELOAD: f64 = 10_000.0;
const STEP: f64 = 100.0;

/// A result with one bolt per bolt of the joint; the additional force
/// grows with the index, so the last bolt is the highest loaded one.
fn typed(joint: &Joint, stop: &Stop) -> Result<Analysis, Finding> {
    let mut analysis = quick(joint, stop)?;
    let bolt = |(index, bolt): (usize, &mcalc_core::model::Bolt)| {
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
