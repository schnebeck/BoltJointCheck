// BoltJointCheck - crates/bjc-app/tests/report_cover.rs
// First page of the report: title block, safeties, assembly, signatures.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::report::card::rounded_down;
use bjc_app::report::cover::Field;
use bjc_app::report::{self, Block, Meta, TextTable};
use bjc_app::samples::{self, Sample};
use bjc_app::session::Session;
use bjc_app::texts::plain_number;
use bjc_core::calc::single::verify;

fn blocks(session: &Session) -> Vec<Block> {
    let meta = Meta {
        file: Some("cover.bjc".to_string()),
        date: "08.12.2026 12:00".to_string(),
    };
    report::blocks(session, &meta).expect("blocks")
}

fn confirmed(sample: &Sample) -> Session {
    let mut session = Session::default();
    session.show_sample(sample).expect("sample");
    session.confirm();
    session
}

/// The tables in front of the page break.
fn cover_tables(blocks: &[Block]) -> Vec<&TextTable> {
    let first = blocks
        .iter()
        .take_while(|block| !matches!(block, Block::PageBreak));
    first
        .filter_map(|block| match block {
            Block::Table(table) => Some(table),
            _ => None,
        })
        .collect()
}

fn values(fields: &[Field]) -> Vec<&str> {
    fields.iter().map(|field| field.value.as_str()).collect()
}

#[test]
fn the_title_block_and_the_signatures_name_project_and_people() {
    let mut session = confirmed(&samples::CYLINDER_COVER);
    session.document.project = "Press 7".to_string();
    session.document.drawing = "P7-001".to_string();
    session.document.checker = "Second Person".to_string();
    session.author.name = "First Person".to_string();
    session.author.company = "Works".to_string();
    session.author.department = "Design".to_string();
    let found = blocks(&session);
    let fields = found.iter().find_map(|block| match block {
        Block::Fields(fields) => Some(fields),
        _ => None,
    });
    let fields = values(fields.expect("title block"));
    for expected in ["Press 7", "P7-001", "Works, Design", "cover.bjc"] {
        assert!(fields.contains(&expected), "{expected}: {fields:?}");
    }
    let lines = found.iter().find_map(|block| match block {
        Block::Signatures(lines) => Some(lines),
        _ => None,
    });
    let names: Vec<&str> = lines
        .expect("signatures")
        .iter()
        .map(|line| line.name.as_str())
        .collect();
    assert_eq!(names, ["First Person", "Second Person", ""]);
}

/// The signatures stand right below the verdict, so that they stay on the
/// first page however many checks and bolt types follow.
#[test]
fn the_signatures_follow_the_verdict() {
    let found = blocks(&confirmed(&samples::CYLINDER_COVER));
    let place = |wanted: fn(&Block) -> bool| found.iter().position(wanted).expect("block");
    let verdict = place(|block| matches!(block, Block::Verdict(_)));
    let lines = place(|block| matches!(block, Block::Signatures(_)));
    assert_eq!(lines, verdict + 1);
}

/// The headline counts the rows of the table of the safeties, so every
/// check counts once.
#[test]
fn the_verdict_counts_the_checks_of_the_cover() {
    for sample in [&samples::CYLINDER_COVER, &samples::CONNECTING_ROD] {
        let found = blocks(&confirmed(sample));
        let count = cover_tables(&found)[0].rows.len();
        let headline = found.iter().find_map(|block| match block {
            Block::Verdict(found) => Some(found.headline.clone()),
            _ => None,
        });
        let headline = headline.expect("verdict");
        let numbers: Vec<usize> = headline
            .split_whitespace()
            .filter_map(|word| word.parse().ok())
            .collect();
        assert_eq!(numbers, [count, count], "{}: {headline}", sample.key);
    }
}

/// The sentence below the safeties counts their rows and points to a step
/// of the table by its name.
#[test]
fn the_smallest_margin_points_to_a_step_of_the_table() {
    for sample in [&samples::CYLINDER_COVER, &samples::CONNECTING_ROD] {
        let found = blocks(&confirmed(sample));
        let table = cover_tables(&found)[0];
        let count = table.rows.len().to_string();
        let sentence = found.iter().find_map(|block| match block {
            Block::Text(text) if text.contains(&count) && text.contains('%') => Some(text),
            _ => None,
        });
        let sentence = sentence.expect("sentence");
        let named = table.rows.iter().any(|row| sentence.contains(&row[0]));
        assert!(named, "{}: {sentence}", sample.key);
    }
}

/// The number of a reserve such as "+1,4 %" or "-1,0 %".
fn reserve_number(text: &str) -> Option<f64> {
    let digits: String = text
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, ',' | '.'))
        .collect();
    let number: f64 = digits.replace(',', ".").parse().ok()?;
    let negative = !text.starts_with('+');
    Some(if negative { -number } else { number })
}

/// The reserve follows the required value, and the sentence below names
/// the smallest one of that column.
#[test]
fn the_reserve_follows_the_requirement_and_the_sentence_names_the_smallest() {
    for sample in [&samples::CYLINDER_COVER, &samples::CONNECTING_ROD] {
        let found = blocks(&confirmed(sample));
        let table = cover_tables(&found)[0];
        let column = 4;
        let shares = table
            .rows
            .iter()
            .filter_map(|row| reserve_number(&row[column]));
        let smallest = shares.min_by(f64::total_cmp).expect("a reserve");
        let text = format!("{:.1}", smallest);
        let forms = [text.clone(), text.replace('.', ",")];
        let sentence = found.iter().any(|block| match block {
            Block::Text(line) => forms.iter().any(|form| line.contains(form)) && line.contains('%'),
            _ => false,
        });
        assert!(sentence, "{}: no sentence with {text}", sample.key);
    }
}

#[test]
fn every_safety_of_the_cover_names_its_bound_and_its_bolt() {
    let found = blocks(&confirmed(&samples::CYLINDER_COVER));
    for row in &cover_tables(&found)[0].rows {
        assert!(!row[3].is_empty(), "no bound: {row:?}");
        assert!(!row[5].is_empty(), "no bolt: {row:?}");
    }
}

#[test]
fn the_card_never_prints_more_torque_than_calculated() {
    let session = confirmed(&samples::CYLINDER_COVER);
    let found = blocks(&session);
    let torque = verify(&session.joint).expect("verification").preload.torque / 1000.0;
    let printed = rounded_down(torque);
    assert!(printed <= torque && printed > 0.99 * torque);
    let card = cover_tables(&found)[1];
    assert!(card.rows[0][1].starts_with(&plain_number(printed)));
}

#[test]
fn numbers_round_down_to_three_digits() {
    assert_eq!(rounded_down(520.931), 520.0);
    assert_eq!(rounded_down(520.0), 520.0);
    assert!((rounded_down(9.876) - 9.87).abs() < 1e-12);
    assert_eq!(rounded_down(1234.0), 1230.0);
    assert_eq!(rounded_down(0.0), 0.0);
}

/// The entries for the report are no input of the calculation.
#[test]
fn the_document_keeps_the_confirmation_and_counts_as_a_change() {
    let mut session = confirmed(&samples::CYLINDER_COVER);
    assert!(!session.modified());
    session.document.revision = "B".to_string();
    assert!(!session.sync());
    assert!(session.is_confirmed());
    assert!(session.modified());
    session.keep();
    assert!(!session.modified());
}
