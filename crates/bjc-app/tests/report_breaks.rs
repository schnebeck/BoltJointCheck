// BoltJointCheck - crates/bjc-app/tests/report_breaks.rs
// Paragraphs, tables and headings of the report break cleanly over pages.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use bjc_app::report::breaks::{faults, first_part, Fault, Flaw, Part, Placed};
use bjc_app::report::{self, Block, Meta, TextTable};
use bjc_app::samples;
use bjc_app::session::Session;

const EDGE: f32 = 277.0;
const HEIGHTS: usize = 44;
const WORKERS: usize = 4;

fn meta() -> Meta {
    Meta {
        file: None,
        date: "20.12.2026 12:00".to_string(),
    }
}

/// Blocks of the report of a project file.
fn report_of(path: &Path) -> Vec<Block> {
    let mut session = Session::default();
    session.open(path).expect("project");
    session.confirm();
    report::blocks(&session, &meta()).expect("input without errors")
}

fn crowded() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reports");
    ["grid-100", "singles-100", "circle-100"]
        .iter()
        .map(|name| folder.join(format!("{name}.bjc")))
        .collect()
}

/// A text of about `lines` lines.
fn text(lines: usize, end: &str) -> String {
    let words = "The bolts carry the load across the interface ".repeat(2 * lines);
    let length = 105 * lines - 40;
    format!("{}{end}", &words[..length.min(words.len())].trim_end())
}

fn table(rows: usize) -> TextTable {
    TextTable {
        caption: "Places".to_string(),
        head: vec!["Bolt".to_string(), "x".to_string()],
        numeric: vec![false, true],
        rows: (0..rows)
            .map(|row| vec![format!("S{row}"), row.to_string()])
            .collect(),
    }
}

/// A table in which every third row names the two below it.
fn grouped(groups: usize) -> TextTable {
    let mut grouped = table(3 * groups);
    let unnamed = grouped.rows.iter_mut().enumerate();
    for (_, row) in unnamed.filter(|(index, _)| index % 3 != 0) {
        row[0].clear();
    }
    grouped
}

#[test]
fn reports_with_a_hundred_bolts_break_cleanly() {
    for path in crowded() {
        let blocks = report_of(&path);
        let longest = blocks.iter().filter_map(|block| match block {
            Block::Table(table) => Some(table.rows.len()),
            _ => None,
        });
        assert_eq!(longest.max(), Some(100), "{path:?}");
        assert_eq!(report::faults(&blocks), Ok(Vec::new()), "{path:?}");
    }
}

#[test]
fn reports_of_the_samples_break_cleanly() {
    for sample in samples::ALL {
        let mut session = Session::default();
        session.show_sample(sample).expect("sample");
        session.confirm();
        let blocks = report::blocks(&session, &meta()).expect("sample without errors");
        assert_eq!(report::faults(&blocks), Ok(Vec::new()));
    }
}

/// Every kind of block in several sizes, with `above` lines before each size.
fn mixed(above: usize) -> Vec<Block> {
    let mut blocks = Vec::new();
    for size in [1, 2, 3, 4, 5, 9, 16, 70, 130] {
        blocks.extend((0..above).map(|_| Block::Text("One line.".to_string())));
        blocks.extend([
            Block::Text(text(size.min(9), ".")),
            Block::Heading("Heading".to_string()),
            Block::Text(text(size.min(6), ":")),
            Block::Point(text(size.min(5), ".")),
            Block::Point(text(2, ".")),
            Block::Point(text(1, ".")),
            Block::Table(table(size)),
            Block::Heading("Heading".to_string()),
            Block::Table(table(size)),
            Block::Table(grouped(size)),
        ]);
    }
    blocks
}

#[test]
fn blocks_break_cleanly_at_every_height() {
    // More lines than a page holds, shared out among the workers.
    let check = |first: usize| {
        for above in (first..HEIGHTS).step_by(WORKERS) {
            let found = report::faults(&mixed(above));
            assert_eq!(found, Ok(Vec::new()), "{above} lines above");
        }
    };
    std::thread::scope(|scope| {
        for first in 0..WORKERS {
            scope.spawn(move || check(first));
        }
    });
}

#[test]
fn a_break_leaves_enough_on_both_sides() {
    assert_eq!(first_part(4, 3, 2), 2);
    assert_eq!(first_part(3, 2, 2), 0);
    assert_eq!(first_part(9, 1, 2), 0);
    assert_eq!(first_part(9, 6, 2), 6);
    assert_eq!(first_part(5, 5, 2), 5);
}

#[test]
fn the_check_names_every_kind_of_fault() {
    let piece = |block: usize, page: usize, part: Part| Placed {
        block,
        page,
        part,
        bottom: 100.0,
    };
    let flaws = |placed: &[Placed]| -> Vec<Flaw> {
        let found = faults(placed, EDGE);
        found.iter().map(|fault: &Fault| fault.flaw).collect()
    };
    let line = |page| piece(0, page, Part::Line);
    assert_eq!(flaws(&[line(0), line(0), line(1)]), [Flaw::LoneLines]);
    assert_eq!(flaws(&[line(0), line(0)]), []);
    let row = |page| piece(1, page, Part::Row);
    let head = |page| piece(1, page, Part::Head);
    let start = [head(0), row(0), row(0), row(0)];
    let with = |rest: &[Placed]| flaws(&[&start[..], rest].concat());
    assert_eq!(with(&[row(1), row(1), row(1)]), [Flaw::MissingHead]);
    assert_eq!(with(&[head(1), row(1)]), [Flaw::LoneRows]);
    assert_eq!(with(&[head(1), row(1), row(1), row(1)]), []);
    let under = piece(1, 1, Part::Under);
    assert_eq!(with(&[head(1), under, under, row(1)]), [Flaw::SplitRows]);
    let heading = piece(0, 0, Part::Heading);
    assert_eq!(flaws(&[heading, head(1)]), [Flaw::LoneHeading]);
    let low = Placed {
        bottom: EDGE + 1.0,
        ..heading
    };
    assert_eq!(flaws(&[low]), [Flaw::PastEdge]);
}

#[test]
fn a_number_stays_with_its_unit() {
    let narrow = report::printable("2\u{202f}%");
    assert_eq!(narrow, "2\u{202f}%");
}
