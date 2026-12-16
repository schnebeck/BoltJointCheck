// MCalc - crates/mcalc-app/tests/samples.rs
// Tests of the sample projects that are part of the program.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use mcalc_app::i18n::tr;
use mcalc_app::samples::{self, Sample};
use mcalc_app::session::Session;
use mcalc_core::calc::CalcKind;
use mcalc_core::coverage::covered;
use mcalc_core::model::Joint;
use mcalc_core::project::Project;
use mcalc_core::validate::{has_errors, validate};

fn shown(sample: &Sample) -> Session {
    let mut session = Session::default();
    session.show_sample(sample).expect("sample");
    session
}

/// The samples show the program at its best: not even a hint.
#[test]
fn no_sample_has_a_finding() {
    for sample in samples::ALL {
        let issues = validate(&shown(sample).joint);
        assert!(issues.is_empty(), "{}: {issues:?}", sample.key);
    }
}

#[test]
fn every_sample_is_confirmed_and_runs_its_calculations() {
    for sample in samples::ALL {
        let mut session = shown(sample);
        if !covered(&session.joint) {
            // Only the FE calculation distributes the loads of this joint.
            session.sync();
            assert!(session.fem.enabled, "{}", sample.key);
            assert!(!has_errors(&validate(&session.joint)), "{}", sample.key);
            continue;
        }
        session.confirm();
        assert!(session.is_confirmed(), "{}", sample.key);
        let runs = &session.checked().expect("checked").runs;
        assert!(!runs.is_empty(), "{}", sample.key);
        for run in runs {
            assert!(run.outcome.is_ok(), "{}: {:?}", sample.key, run.kind);
        }
    }
}

/// The joint with the material names that the samples carry.
fn named(mut joint: Joint) -> Joint {
    for body in &mut joint.bodies {
        body.material.name = tr("material.steel").to_string();
    }
    joint
}

#[test]
fn pattern_and_row_are_the_joints_of_the_core() {
    assert_eq!(shown(&samples::PATTERN).joint, named(Joint::example()));
    assert_eq!(shown(&samples::ROW).joint, named(Joint::example_row()));
    assert_eq!(Session::default().joint, named(Joint::example()));
    let row = samples::ROW.project().expect("sample");
    assert_eq!(row.calculations, CalcKind::ALL);
}

#[test]
fn sample_leaves_the_file_of_the_session() {
    let mut session = Session::default();
    session.file = Some(PathBuf::from("joint.mcalc"));
    session.show_sample(&samples::PISTON).expect("sample");
    assert!(session.file.is_none());
    assert_eq!(session.joint.bolts().len(), 1);
}

#[test]
fn sample_documents_keep_the_form_the_program_writes() {
    for sample in samples::ALL {
        let project = sample.project().expect("sample");
        let text = project.to_text().expect("text");
        assert_eq!(Project::from_text(&text).expect("project"), project);
    }
}
