// MCalc - crates/mcalc-app/tests/texts.rs
// Every text key used in the sources has a text in the localization file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use mcalc_app::i18n;

/// Upper bound for the source files of both crates.
const MAX_FILES: usize = 500;

fn source_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("source directory is readable") {
        let path = entry.expect("directory entry is readable").path();
        if path.is_dir() {
            source_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
        assert!(found.len() <= MAX_FILES, "more source files than expected");
    }
}

fn is_key_part(part: &str) -> bool {
    let allowed = |c: char| c.is_ascii_lowercase() || c == '_';
    !part.is_empty() && part.chars().all(allowed)
}

/// String literals of the form "section.name" are text keys.
fn keys_in(source: &str) -> BTreeSet<String> {
    source
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|literal| {
            let parts: Vec<&str> = literal.split('.').collect();
            parts.len() == 2 && parts.iter().all(|part| is_key_part(part))
        })
        .map(str::to_string)
        .collect()
}

#[test]
fn every_key_has_a_german_text() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    source_files(&manifest_dir.join("src"), &mut files);
    source_files(&manifest_dir.join("../mcalc-core/src"), &mut files);
    let texts = i18n::german();
    let mut used = BTreeSet::new();
    for file in &files {
        let source = fs::read_to_string(file).expect("source file is UTF-8");
        used.extend(keys_in(&source));
    }
    assert!(
        used.len() > 40,
        "key scan found too few keys: {}",
        used.len()
    );
    let missing: Vec<&String> = used
        .iter()
        .filter(|key| !texts.contains_key(*key))
        .collect();
    assert!(missing.is_empty(), "keys without text: {missing:?}");
    let unused: Vec<&String> = texts.keys().filter(|key| !used.contains(*key)).collect();
    assert!(unused.is_empty(), "texts without use: {unused:?}");
}

#[test]
fn placeholders_are_filled() {
    let text = i18n::fill("issue.body_apart", &["P2", "P1"]);
    assert!(text.contains("P2"));
    assert!(text.contains("P1"));
    assert!(!text.contains('{'));
}
