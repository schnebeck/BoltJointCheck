// BoltJointCheck - crates/bjc-app/tests/bedded_choice.rs
// The bolt row model is offered and run only for a row of equal pitch.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use bjc_app::app::draw;
use bjc_app::samples::{self, Sample};
use bjc_app::session::{CalcRun, Selection, Session};
use bjc_app::ui::bedded_choice::fit_text;
use bjc_core::calc::bedded_fit::{row_fit, RowFit};
use bjc_core::calc::{CalcError, CalcKind};
use bjc_core::project::Project;
use eframe::egui;

/// A session on the sample with the bolt row model switched on.
fn chosen(sample: &Sample) -> Session {
    let mut session = Session::default();
    session.show_sample(sample).expect("sample");
    for selection in &mut session.selections {
        if selection.kind == CalcKind::BeddedBeam {
            selection.enabled = true;
        }
    }
    session
}

fn ran(session: &Session) -> Vec<CalcKind> {
    let checked = session.checked().expect("checked");
    checked.runs.iter().map(|run| run.kind).collect()
}

fn draw_once(session: &mut Session) {
    let context = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1500.0, 950.0),
        )),
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| draw(ui, session));
    output.textures_delta.clear();
}

fn bedded_enabled(session: &Session) -> bool {
    let bedded = |entry: &&Selection| entry.kind == CalcKind::BeddedBeam;
    session
        .selections
        .iter()
        .find(bedded)
        .expect("entry")
        .enabled
}

#[test]
fn a_row_joint_offers_and_runs_the_row_model() {
    let mut session = chosen(&samples::ROW);
    assert_eq!(row_fit(&session.joint), RowFit::Row);
    draw_once(&mut session);
    session.confirm();
    assert!(ran(&session).contains(&CalcKind::BeddedBeam));
}

#[test]
fn a_circle_joint_neither_offers_nor_runs_the_row_model() {
    let mut session = chosen(&samples::FLANGE);
    assert_eq!(row_fit(&session.joint), RowFit::Circle);
    assert!(!fit_text(RowFit::Circle).is_empty());
    draw_once(&mut session);
    session.confirm();
    let checked = session.checked().expect("checked");
    assert!(!ran(&session).contains(&CalcKind::BeddedBeam));
    let not_a_row = |run: &CalcRun| matches!(run.outcome, Err(CalcError::NotARow));
    assert!(!checked.runs.iter().any(not_a_row));
    assert!(bedded_enabled(&session), "the stored choice stays");
}

#[test]
fn the_stored_choice_round_trips() {
    let session = chosen(&samples::FLANGE);
    let text = session.project().to_text().expect("text");
    let project = Project::from_text(&text).expect("project");
    assert!(project.calculations.contains(&CalcKind::BeddedBeam));

    let folder: PathBuf =
        std::env::temp_dir().join(format!("boltjointcheck-bedded-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let path = folder.join("row-choice");
    let mut saved = chosen(&samples::ROW);
    saved.save(&path).expect("save");
    let mut opened = Session::default();
    opened.open(&path).expect("open");
    assert!(bedded_enabled(&opened));
    assert_eq!(opened.selections, saved.selections);
    for selection in &mut saved.selections {
        selection.enabled = selection.kind != CalcKind::BeddedBeam;
    }
    saved.save(&path).expect("save");
    opened.open(&path).expect("open");
    assert!(!bedded_enabled(&opened));
    std::fs::remove_dir_all(&folder).expect("cleanup");
}
