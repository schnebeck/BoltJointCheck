// BoltJointCheck - crates/bjc-app/tests/report.rs
// Tests of the project file handling of the session and of the PDF report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use bjc_app::i18n::{self, tr};
use bjc_app::report::{self, Block, Meta, ReportError};
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_app::verdict::{Outcome, Verdict};
use bjc_core::calc::CalcKind;
use bjc_core::fittings::Washer;
use bjc_core::model::Joint;

/// Limiting surface pressure of the washers in MPa.
const LIMIT_PRESSURE: f64 = 700.0;

/// Start of a page object; the page tree is named with a further letter.
const PAGE_MARK: &[u8] = b"/Type/Page/";

fn meta() -> Meta {
    Meta {
        file: Some("flange.bjc".to_string()),
        date: "08.12.2026 12:00".to_string(),
    }
}

fn confirmed() -> Session {
    let mut session = Session::default();
    session.confirm();
    assert!(session.is_confirmed());
    session
}

fn count(bytes: &[u8], mark: &[u8]) -> usize {
    bytes
        .windows(mark.len())
        .filter(|window| *window == mark)
        .count()
}

fn scratch_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("boltjointcheck-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    folder
}

#[test]
fn report_needs_a_confirmed_input() {
    let session = Session::default();
    assert_eq!(
        report::render(&session, &meta()),
        Err(ReportError::NotConfirmed)
    );
    assert!(report::blocks(&session, &meta()).is_none());
}

#[test]
fn report_holds_input_sketch_check_and_every_calculation() {
    let session = confirmed();
    let blocks = report::blocks(&session, &meta()).expect("blocks");
    let headings = blocks
        .iter()
        .filter(|block| matches!(block, Block::Heading(_)))
        .count();
    let tables = blocks
        .iter()
        .filter(|block| matches!(block, Block::Table(_)))
        .count();
    let sketches = blocks
        .iter()
        .filter(|block| matches!(block, Block::Sketch(_)))
        .count();
    let runs = &session.checked().expect("checked").runs;
    let result_tables: usize = runs
        .iter()
        .map(|run| run.outcome.as_ref().expect("result").len())
        .sum();
    // Safeties, assembly, assumptions, inputs and the check of the inputs.
    assert_eq!(headings, 5 + runs.len());
    // Bodies, materials, fastener types, bolt patterns, loads and the values
    // of the whole joint; before them the safeties, the card for the
    // assembly and the origin of the assumed values. The single bolts of the
    // example need no table of their places beside the one of the patterns.
    assert_eq!(tables, 9 + result_tables);
    assert_eq!(sketches, 1);
    for block in &blocks {
        let Block::Table(table) = block else {
            continue;
        };
        assert_eq!(table.head.len(), table.numeric.len(), "{}", table.caption);
        assert!(
            table.rows.iter().all(|row| row.len() == table.head.len()),
            "{}",
            table.caption
        );
    }
}

fn captions(session: &Session) -> Vec<String> {
    let blocks = report::blocks(session, &meta()).expect("blocks");
    let caption = |block: &Block| match block {
        Block::Table(table) => Some(table.caption.clone()),
        _ => None,
    };
    blocks.iter().filter_map(caption).collect()
}

#[test]
fn report_of_the_bolt_row_holds_every_calculation() {
    let mut session = Session::default();
    session.show_sample(&samples::ROW).expect("sample");
    session.confirm();
    let runs = &session.checked().expect("checked").runs;
    assert_eq!(runs.len(), CalcKind::ALL.len());
    assert!(runs.iter().all(|run| run.outcome.is_ok()));
    let captions = captions(&session);
    assert!(captions.contains(&tr("table.bedded_model").to_string()));
    assert!(captions.contains(&tr("table.bedded_loads").to_string()));
    assert!(captions.contains(&tr("input.fasteners").to_string()));
    assert!(captions.contains(&tr("table.engagement").to_string()));
    let bytes = report::render(&session, &meta()).expect("report");
    assert!(bytes.starts_with(b"%PDF-"));
}

#[test]
fn report_lists_the_washers() {
    let mut session = Session::default();
    session.show_sample(&samples::ROW).expect("sample");
    let fastener = &mut session.joint.fasteners[0];
    fastener.washer_head = Some(Washer::for_size(12.0, LIMIT_PRESSURE));
    session.confirm();
    let blocks = report::blocks(&session, &meta()).expect("blocks");
    let table = |caption: &str| {
        let named = |block: &Block| match block {
            Block::Table(table) if table.caption == caption => Some(table.rows.clone()),
            _ => None,
        };
        blocks.iter().find_map(named).expect("table")
    };
    let starts = |rows: &[Vec<String>], name: &str| {
        let named = |row: &&Vec<String>| row[0].starts_with(name);
        rows.iter().filter(named).count()
    };
    // Five rows of the washer under the head, none of a washer under a nut.
    let fasteners = table(tr("input.fasteners"));
    assert_eq!(starts(&fasteners, tr("assembly.washer_head")), 5);
    assert_eq!(starts(&fasteners, tr("assembly.washer_nut")), 0);
    assert_eq!(starts(&fasteners, tr("assembly.nut_class")), 0);
    // The body with the internal thread belongs to the whole joint.
    let joint = table(tr("input.assembly"));
    assert_eq!(starts(&joint, tr("assembly.tapped_body")), 1);
    assert!(captions(&session).contains(&tr("table.bearings").to_string()));
}

#[test]
fn report_is_a_pdf_with_several_pages() {
    let bytes = report::render(&confirmed(), &meta()).expect("report");
    assert!(bytes.starts_with(b"%PDF-"));
    let pages = count(&bytes, PAGE_MARK);
    assert!((2..=8).contains(&pages), "{pages} pages");
    // The document claims no prepress standard.
    assert_eq!(count(&bytes, b"GTS_PDFX"), 0);
    assert_eq!(count(&bytes, b"OutputIntent"), 0);
}

#[test]
fn report_of_a_failed_calculation_still_renders() {
    let mut session = Session::default();
    session.joint.fasteners[0].diameter = 13.0;
    session.confirm();
    assert!(session.is_confirmed());
    let bytes = report::render(&session, &meta()).expect("report");
    assert!(bytes.starts_with(b"%PDF-"));
}

/// Texts of the Windows installer dialogs, which never reach the report.
const INSTALLER_SECTION: &str = "setup.";

#[test]
fn typeface_holds_every_character_of_the_texts() {
    for code in i18n::codes() {
        for (key, text) in i18n::texts(code).expect("language") {
            if key.starts_with(INSTALLER_SECTION) {
                continue;
            }
            assert_eq!(&report::printable(text), text, "{code}: {key}");
        }
    }
    let session = confirmed();
    for block in report::blocks(&session, &meta()).expect("blocks") {
        let Block::Table(table) = block else {
            continue;
        };
        for cell in table.rows.iter().flatten().chain(&table.head) {
            assert_eq!(&report::printable(cell), cell, "{}", table.caption);
        }
    }
}

#[test]
fn report_is_written_to_a_file() {
    let folder = scratch_folder("report");
    let path = folder.join("report-of-the-joint");
    report::write(&path, &confirmed(), &meta()).expect("report");
    assert!(std::fs::metadata(&path).expect("file").len() > 10_000);
    std::fs::remove_dir_all(&folder).expect("cleanup");
}

#[test]
fn session_saves_and_opens_its_input() {
    let folder = scratch_folder("session");
    let path = folder.join("joint-under-test");
    let mut saved = Session::default();
    saved.joint.patterns[1].z = 61.5;
    saved.selections[0].enabled = false;
    saved.save(&path).expect("save");
    assert_eq!(saved.file.as_deref(), Some(path.as_path()));

    let mut opened = Session::default();
    opened.joint = Joint::default();
    opened.settle(false);
    opened.confirm();
    opened.open(&path).expect("open");
    assert_eq!(opened.joint, saved.joint);
    assert_eq!(opened.selections, saved.selections);
    assert!(opened.checked().is_none());
    assert_eq!(opened.file_name().as_deref(), Some("joint-under-test"));
    // No step leads back to the input that was there before the file.
    assert!(!opened.can_undo());
    assert!(!opened.undo());

    let missing = folder.join("no-such-project");
    assert!(opened.open(&missing).is_err());
    assert_eq!(opened.joint, saved.joint);
    std::fs::remove_dir_all(&folder).expect("cleanup");
}

/// The first block after title, file and date.
fn verdict_of(session: &Session) -> Verdict {
    let blocks = report::blocks(session, &meta()).expect("blocks");
    let first_heading = blocks
        .iter()
        .position(|block| matches!(block, Block::Heading(_)))
        .expect("heading");
    let found = blocks[..first_heading]
        .iter()
        .find_map(|block| match block {
            Block::Verdict(found) => Some(found.clone()),
            _ => None,
        });
    found.expect("verdict above the inputs")
}

#[test]
fn report_starts_with_the_verdict() {
    let found = verdict_of(&confirmed());
    assert_eq!(found.outcome, Outcome::Passed, "{}", found.headline);
    assert!(found.lines.is_empty());
}

#[test]
fn failed_verdict_names_the_failing_rows() {
    let mut session = Session::default();
    // A clamp load that no bolt of the joint can hold.
    session.joint.assembly.clamp_load = 1.0e7;
    session.confirm();
    let found = verdict_of(&session);
    assert_eq!(found.outcome, Outcome::Failed, "{}", found.headline);
    assert!(!found.lines.is_empty());
    // One fastener type: each line names its check without the table.
    for line in &found.lines {
        assert!(line.starts_with('R'), "{line}");
        assert!(!line.contains(" \u{2013} "), "{line}");
    }
}
