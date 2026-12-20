// BoltJointCheck - crates/bjc-app/tests/fastener_types.rs
// Tests of window and report for joints with several fastener types.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use eframe::egui;

use bjc_app::app::draw;
use bjc_app::i18n::{fill, tr};
use bjc_app::messages::failure_text;
use bjc_app::report::{self, Block, Meta, TextTable};
use bjc_app::session::Session;
use bjc_core::assembly::StrengthClass;
use bjc_core::calc::{CalcError, CalcKind};

fn frame(context: &egui::Context, session: &mut Session) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1500.0, 950.0),
        )),
        ..Default::default()
    };
    let mut output = context.run_ui(input, |ui| draw(ui, session));
    assert!(!output.shapes.is_empty());
    // No renderer takes the font texture here.
    output.textures_delta.clear();
}

fn meta() -> Meta {
    Meta {
        file: None,
        date: "2026-01-01 00:00".to_string(),
    }
}

/// The start joint with the bolts S3 and S4 of a copy of its type in
/// class 10.9.
fn two_types() -> Session {
    let mut session = Session::default();
    let joint = &mut session.joint;
    let copy = joint.copy_fastener(0).expect("copy");
    joint.fasteners[copy].strength = StrengthClass::Class109;
    joint.patterns[2].fastener = copy;
    joint.patterns[3].fastener = copy;
    session
}

fn tables(session: &Session) -> Vec<TextTable> {
    let blocks = report::blocks(session, &meta()).expect("blocks");
    let table = |block: Block| match block {
        Block::Table(table) => Some(table),
        _ => None,
    };
    blocks.into_iter().filter_map(table).collect()
}

fn named<'a>(tables: &'a [TextTable], caption: &str) -> Vec<&'a TextTable> {
    let own = |table: &&TextTable| table.caption == caption;
    tables.iter().filter(own).collect()
}

#[test]
fn window_draws_the_forms_of_two_types_and_leaves_the_input_as_it_is() {
    let context = egui::Context::default();
    let mut session = two_types();
    let joint = session.joint.clone();
    frame(&context, &mut session);
    frame(&context, &mut session);
    assert_eq!(session.joint, joint);
    session.confirm();
    frame(&context, &mut session);
    let checked = session.checked().expect("checked");
    assert!(checked.issues.is_empty());
    assert!(checked.runs.iter().all(|run| run.outcome.is_ok()));
}

#[test]
fn report_has_a_column_and_result_tables_for_every_type() {
    let mut session = two_types();
    session.confirm();
    let tables = tables(&session);
    let types = named(&tables, tr("input.fasteners"));
    assert_eq!(types.len(), 1);
    let names = ["M12", "M12 (2)"];
    assert_eq!(types[0].head[1..3], names);
    assert_eq!(types[0].head.len(), 4);
    assert_eq!(types[0].rows[0][1..3], ["2", "2"]);
    let strength = |row: &&Vec<String>| row[0] == tr("assembly.strength");
    let classes = types[0].rows.iter().find(strength).expect("strength");
    assert_eq!(classes[1..3], ["8.8", "10.9"]);
    for name in names {
        for title in ["table.checks", "table.preload", "table.bolt_demands"] {
            let caption = fill("table.of_type", &[tr(title), name]);
            assert_eq!(named(&tables, &caption).len(), 1, "{caption}");
        }
    }
    // Single bolts stand with their places in the table of the patterns.
    assert!(named(&tables, tr("input.bolt_places")).is_empty());
    let patterns = named(&tables, tr("input.bolts"))[0];
    let columns = patterns.head.len();
    let kinds: Vec<&str> = patterns
        .rows
        .iter()
        .map(|row| row[columns - 2].as_str())
        .collect();
    assert_eq!(kinds, ["M12", "M12", "M12 (2)", "M12 (2)"]);
    assert_eq!(patterns.rows[3][columns - 2], "M12 (2)");
    assert_eq!(patterns.rows[3][columns - 1], tr("seat.face"));
    let bytes = report::render(&session, &meta()).expect("report");
    assert!(bytes.starts_with(b"%PDF-"));
}

#[test]
fn one_type_keeps_the_plain_titles() {
    let mut session = Session::default();
    session.confirm();
    let tables = tables(&session);
    assert_eq!(named(&tables, tr("table.preload")).len(), 1);
    let marked = fill("table.of_type", &[tr("table.preload"), "M12"]);
    assert!(named(&tables, &marked).is_empty());
}

#[test]
fn more_types_than_fit_a_page_fill_further_tables() {
    let mut session = Session::default();
    for _ in 0..3 {
        session.joint.copy_fastener(0).expect("copy");
    }
    session.confirm();
    let tables = tables(&session);
    let types = named(&tables, tr("input.fasteners"));
    assert_eq!(types.len(), 2);
    assert_eq!(types[0].head.len(), 5);
    assert_eq!(types[1].head[1], "M12 (4)");
    // The copies hold no bolts.
    assert_eq!(types[1].rows[0][1], "0");
    assert_eq!(named(&tables, tr("table.preload")).len(), 1);
}

#[test]
fn unequal_nominal_diameters_are_a_warning_and_a_named_failure() {
    let mut session = two_types();
    let small = &mut session.joint.fasteners[1];
    small.diameter = 10.0;
    small.pitch = 1.5;
    assert!(small.apply_standard_sizes());
    session.confirm();
    assert!(session.is_confirmed());
    let checked = session.checked().expect("checked");
    assert_eq!(checked.issues.len(), 1);
    for run in &checked.runs {
        let model = [CalcKind::RigidBody, CalcKind::SingleBolt].contains(&run.kind);
        assert!(model, "{:?}", run.kind);
        assert_eq!(run.outcome, Err(CalcError::MixedDiameters));
    }
    assert!(failure_text(CalcError::MixedDiameters).contains("6.3.1.1"));
    let bytes = report::render(&session, &meta()).expect("report");
    assert!(bytes.starts_with(b"%PDF-"));
}
