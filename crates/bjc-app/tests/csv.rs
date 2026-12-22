// BoltJointCheck - crates/bjc-app/tests/csv.rs
// Tables of the report as comma-separated values.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Mutex;

use bjc_app::i18n;
use bjc_app::report::{blocks, csv, Block, Meta, TextTable};
use bjc_app::session::Session;

fn table(rows: &[[&str; 2]]) -> Block {
    let text = |words: &[&str]| words.iter().map(|word| word.to_string()).collect();
    Block::Table(TextTable {
        caption: String::new(),
        head: text(&["a", "b"]),
        numeric: vec![false, true],
        rows: rows.iter().map(|row| text(row)).collect(),
    })
}

/// The language belongs to the whole process, so the tests take turns.
static LANGUAGE: Mutex<()> = Mutex::new(());

#[test]
fn fields_are_quoted_and_signs_readable() {
    let _turn = LANGUAGE.lock();
    i18n::set("de");
    let content = [
        Block::Heading("Title".to_string()),
        table(&[
            ["one; \"two\"", "\u{2212}1,5"],
            ["F_Mzul", "\u{2212}"],
            ["my\\_part", "0"],
        ]),
    ];
    let expected = "\u{feff}Title\r\na;b\r\n\"one; \"\"two\"\"\";-1,5\r\n";
    let found = csv::text(&content);
    assert!(found.starts_with(expected), "{found}");
    assert!(found.contains("F_Mzul;\u{2212}\r\n"));
    assert!(found.contains("my_part;0"));
    i18n::set("en");
    assert!(csv::text(&content).contains("a,b\r\n"));
}

#[test]
fn every_table_of_the_report_is_in_the_file() {
    let _turn = LANGUAGE.lock();
    i18n::set("en");
    let mut session = Session::default();
    session.confirm();
    let found = blocks(&session, &Meta::now(&session)).expect("confirmed");
    let tables = found
        .iter()
        .filter(|block| matches!(block, Block::Table(_)))
        .count();
    let text = csv::text(&found);
    assert!(tables > 5);
    // The title block and the verdict end with an empty line as well.
    assert_eq!(text.matches("\r\n\r\n").count(), tables + 2);
    assert!(csv::is_named(std::path::Path::new("a/b.CSV")));
    assert!(!csv::is_named(std::path::Path::new("a/csv.pdf")));
}
