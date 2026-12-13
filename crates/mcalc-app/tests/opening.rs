// MCalc - crates/mcalc-app/tests/opening.rs
// Tests of the choice among dropped files and of the file named at start.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use mcalc_app::app::McalcApp;
use mcalc_app::opening::{self, Choice};
use mcalc_app::session::Session;
use mcalc_app::ui::files;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

fn arguments(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

#[test]
fn project_extension_is_matched_in_any_case() {
    assert!(opening::is_project(Path::new("a/joint.mcalc")));
    assert!(opening::is_project(Path::new("JOINT.MCALC")));
    assert!(opening::is_project(Path::new(
        "C:\\Projekte\\Flansch Deckel.McAlc"
    )));
    assert!(!opening::is_project(Path::new("joint.pdf")));
    assert!(!opening::is_project(Path::new("mcalc")));
    assert!(!opening::is_project(Path::new("joint.mcalc.bak")));
}

#[test]
fn first_project_file_opens_and_the_others_are_named() {
    let dropped = paths(&["notes.txt", "b/first.mcalc", "second.MCALC", "plan.pdf"]);
    let expected = Choice::Open {
        path: PathBuf::from("b/first.mcalc"),
        skipped: paths(&["notes.txt", "second.MCALC", "plan.pdf"]),
    };
    assert_eq!(opening::choose(&dropped), expected);
}

#[test]
fn a_single_project_file_leaves_nothing_skipped() {
    let choice = opening::choose(&paths(&["joint.mcalc"]));
    let Choice::Open { skipped, .. } = choice else {
        panic!("expected the file to open");
    };
    assert!(skipped.is_empty());
    assert_eq!(opening::skipped_note(&skipped), None);
}

#[test]
fn files_without_project_are_refused() {
    let dropped = paths(&["x/plan.pdf", "notes.txt"]);
    assert_eq!(opening::choose(&dropped), Choice::Refused(dropped.clone()));
    let note = opening::refused_note(&dropped);
    assert!(note.contains("plan.pdf, notes.txt"), "{note}");
    assert!(note.contains(".mcalc"), "{note}");
    assert!(!note.contains("x/"), "{note}");
    assert_eq!(opening::choose(&[]), Choice::Nothing);
}

#[test]
fn skipped_note_names_files_without_folders() {
    let note = opening::skipped_note(&paths(&["a/b/one.txt", "two.mcalc"]));
    let note = note.expect("note");
    assert!(note.contains("one.txt, two.mcalc"), "{note}");
    assert!(!note.contains("a/b"), "{note}");
}

#[test]
fn start_path_is_the_first_argument() {
    assert_eq!(opening::start_path(arguments(&["mcalc"])), None);
    assert_eq!(opening::start_path(Vec::new()), None);
    let named = arguments(&["mcalc", "C:\\Meine Projekte\\Flansch.mcalc", "extra"]);
    let expected = PathBuf::from("C:\\Meine Projekte\\Flansch.mcalc");
    assert_eq!(opening::start_path(named), Some(expected));
}

#[test]
fn missing_file_leaves_the_input_and_reports_the_error() {
    let mut session = Session::default();
    let before = session.joint.clone();
    files::open_path(&mut session, Path::new("does-not-exist/joint.mcalc"));
    let notice = session.notice.as_ref().expect("notice");
    assert!(notice.failed);
    assert!(notice.text.contains("joint.mcalc"), "{}", notice.text);
    assert_eq!(session.joint, before);
    assert_eq!(session.file, None);
}

#[test]
fn sample_file_opens_by_path() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/flange-circle.mcalc");
    let mut session = Session::default();
    files::open_path(&mut session, &path);
    let notice = session.notice.as_ref().expect("notice");
    assert!(!notice.failed, "{}", notice.text);
    assert_eq!(session.file.as_deref(), Some(path.as_path()));
    let _window = McalcApp::new(Some(&path), None);
}
