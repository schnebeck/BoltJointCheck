// BoltJointCheck - crates/bjc-app/tests/predecessor.rs
// Files and settings of MCalc in this program.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use bjc_app::opening;
use bjc_app::predecessor::{copy_settings, MCALC_KEY};
use bjc_app::preferences::Preferences;
use bjc_app::session::Session;

#[derive(Default)]
struct Memory(HashMap<String, String>);

impl eframe::Storage for Memory {
    fn get_string(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.0.insert(key.to_string(), value);
    }

    fn remove_string(&mut self, key: &str) {
        self.0.remove(key);
    }

    fn flush(&mut self) {}
}

fn empty_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("bjc-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("folder");
    folder
}

#[test]
fn project_files_of_mcalc_open() {
    assert!(opening::is_project(Path::new("a/joint.mcalc")));
    assert!(opening::is_project(Path::new("JOINT.MCALC")));
    assert!(!opening::is_project(Path::new("joint.mcalc.bak")));
}

#[test]
fn settings_are_copied_once_and_the_original_stays() {
    let folder = empty_folder("settings");
    let from = folder.join("old");
    let to = folder.join("new");
    assert!(!copy_settings(&from, &to).expect("nothing to copy"));
    fs::create_dir_all(&from).expect("folder");
    fs::write(from.join("app.ron"), "first").expect("file");
    assert!(copy_settings(&from, &to).expect("copied"));
    fs::write(from.join("app.ron"), "second").expect("file");
    assert!(!copy_settings(&from, &to).expect("kept"));
    let kept = fs::read_to_string(to.join("app.ron")).expect("file");
    assert_eq!(kept, "first");
    fs::remove_dir_all(&folder).expect("cleaned");
}

#[test]
fn the_own_settings_come_before_those_of_mcalc() {
    let mut session = Session::default();
    session.shown.loads = !session.shown.loads;
    let mut storage = Memory::default();
    eframe::set_value(&mut storage, MCALC_KEY, &Preferences::of(&session));
    let taken = Preferences::load(Some(&storage)).expect("settings of MCalc");
    assert_eq!(taken.loads, session.shown.loads);
    Preferences::of(&Session::default()).store(&mut storage);
    let own = Preferences::load(Some(&storage)).expect("own settings");
    assert_eq!(own.loads, Session::default().shown.loads);
}
