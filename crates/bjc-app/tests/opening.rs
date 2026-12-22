// BoltJointCheck - crates/bjc-app/tests/opening.rs
// Tests of the choice among dropped files and of the file named at start.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use bjc_app::app::BjcApp;
use bjc_app::opening::{self, with_extension, Choice};
use bjc_app::session::Session;
use bjc_app::ui::files;
use bjc_core::project::READ_EXTENSIONS;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

fn arguments(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

#[test]
fn project_extension_is_matched_in_any_case() {
    assert!(opening::is_project(Path::new("a/joint.bjc")));
    assert!(opening::is_project(Path::new("JOINT.BJC")));
    assert!(opening::is_project(Path::new(
        "C:\\Projekte\\Flansch Deckel.BjC"
    )));
    assert!(!opening::is_project(Path::new("joint.pdf")));
    assert!(!opening::is_project(Path::new("boltjointcheck")));
    assert!(!opening::is_project(Path::new("joint.bjc.bak")));
}

#[test]
fn first_project_file_opens_and_the_others_are_named() {
    let dropped = paths(&["notes.txt", "b/first.bjc", "second.BJC", "plan.pdf"]);
    let expected = Choice::Open {
        path: PathBuf::from("b/first.bjc"),
        skipped: paths(&["notes.txt", "second.BJC", "plan.pdf"]),
    };
    assert_eq!(opening::choose(&dropped), expected);
}

#[test]
fn a_single_project_file_leaves_nothing_skipped() {
    let choice = opening::choose(&paths(&["joint.bjc"]));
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
    assert!(note.contains(".bjc"), "{note}");
    assert!(!note.contains("x/"), "{note}");
    assert_eq!(opening::choose(&[]), Choice::Nothing);
}

#[test]
fn skipped_note_names_files_without_folders() {
    let note = opening::skipped_note(&paths(&["a/b/one.txt", "two.bjc"]));
    let note = note.expect("note");
    assert!(note.contains("one.txt, two.bjc"), "{note}");
    assert!(!note.contains("a/b"), "{note}");
}

#[test]
fn start_path_is_the_first_argument() {
    assert_eq!(opening::start_path(arguments(&["boltjointcheck"])), None);
    assert_eq!(opening::start_path(Vec::new()), None);
    let named = arguments(&["boltjointcheck", "C:\\Meine Projekte\\Flansch.bjc", "extra"]);
    let expected = PathBuf::from("C:\\Meine Projekte\\Flansch.bjc");
    assert_eq!(opening::start_path(named), Some(expected));
}

#[test]
fn missing_file_leaves_the_input_and_reports_the_error() {
    let mut session = Session::default();
    let before = session.joint.clone();
    files::open_path(&mut session, Path::new("does-not-exist/joint.bjc"));
    let notice = session.notice.as_ref().expect("notice");
    assert!(notice.failed);
    assert!(notice.text.contains("joint.bjc"), "{}", notice.text);
    assert_eq!(session.joint, before);
    assert_eq!(session.file, None);
}

#[test]
fn sample_file_opens_by_path() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/flange-circle.bjc");
    let mut session = Session::default();
    files::open_path(&mut session, &path);
    let notice = session.notice.as_ref().expect("notice");
    assert!(!notice.failed, "{}", notice.text);
    assert_eq!(session.file.as_deref(), Some(path.as_path()));
    let _window = BjcApp::new(Some(&path), None);
}

#[test]
fn a_chosen_name_gets_the_extension_it_lacks() {
    let named = |name: &str| with_extension(Path::new(name), &READ_EXTENSIONS);
    assert_eq!(named("dir/flange"), Path::new("dir/flange.bjc"));
    assert_eq!(named("dir/M12x1.5"), Path::new("dir/M12x1.5.bjc"));
    assert_eq!(named("dir/flange.BJC"), Path::new("dir/flange.BJC"));
    assert_eq!(named("dir/flange.mcalc"), Path::new("dir/flange.mcalc"));
}

/// A project calculated with the finite element method opens with it.
#[test]
fn a_project_brings_its_load_distribution() {
    let folder = std::env::temp_dir().join(format!("bjc-method-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("folder");
    let path = folder.join("joint.bjc");
    let mut session = Session::default();
    session.fem.enabled = true;
    session.save(&path).expect("saved");
    let mut other = Session::default();
    assert!(!other.fem.enabled);
    other.open(&path).expect("opened");
    assert!(other.fem.enabled);
    std::fs::remove_dir_all(&folder).expect("cleaned");
}
