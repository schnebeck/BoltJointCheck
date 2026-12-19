// BoltJointCheck - crates/bjc-app/tests/languages.rs
// Tests that every language holds the same texts in its own words.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeSet, HashMap};

use bjc_app::i18n;

/// Keys that a language may hold or leave out: the names in the samples.
const OPTIONAL: &str = "names.";

/// Highest placeholder number that a text may use.
const MAX_PLACEHOLDER: usize = 9;

fn languages() -> Vec<(&'static str, &'static HashMap<String, String>)> {
    let codes = i18n::codes();
    assert!(codes.len() >= 2, "fewer languages than expected: {codes:?}");
    codes
        .into_iter()
        .map(|code| (code, i18n::texts(code).expect("language")))
        .collect()
}

fn required(texts: &HashMap<String, String>) -> BTreeSet<&str> {
    let keys = texts.keys().map(String::as_str);
    keys.filter(|key| !key.starts_with(OPTIONAL)).collect()
}

fn placeholders(text: &str) -> BTreeSet<usize> {
    let used = |number: &usize| text.contains(&format!("{{{number}}}"));
    (0..=MAX_PLACEHOLDER).filter(used).collect()
}

/// Index of the rigid-body value in each language; the symbols compare
/// with the English one.
const RIGID_INDEX: [(&str, &str); 1] = [("_starr", "_rigid")];

/// Text with a decimal point between digits, the way English writes R_p0.2.
fn decimal_points(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let digit = |index: Option<usize>| {
        index
            .and_then(|index| characters.get(index))
            .is_some_and(char::is_ascii_digit)
    };
    let point = |index: usize| {
        characters[index] == ',' && digit(index.checked_sub(1)) && digit(Some(index + 1))
    };
    let shown = |index: usize| if point(index) { '.' } else { characters[index] };
    (0..characters.len()).map(shown).collect()
}

/// Formula symbols of a text: a name with a subscript, such as F_KR.
fn symbols(text: &str) -> BTreeSet<String> {
    let mut text = decimal_points(text);
    for (own, common) in RIGID_INDEX {
        text = text.replace(own, common);
    }
    let words = text.split(|c: char| {
        c.is_whitespace() || "()[],;:/=<>\u{2264}\u{2265}\u{b7}\u{d7}".contains(c)
    });
    let symbol = |word: &&str| word.contains('_') && !word.starts_with('_');
    words.filter(symbol).map(trim).map(str::to_string).collect()
}

/// Word without the punctuation and quotation marks around it.
fn trim(word: &str) -> &str {
    let end = ['.', '-', '\u{2026}', '\u{201c}', '\u{201d}'];
    word.trim_end_matches(end)
        .trim_start_matches(['\u{201c}', '\u{201e}'])
}

#[test]
fn every_language_names_itself() {
    for (code, texts) in languages() {
        let name = texts.get("language.name").expect("language.name");
        assert!(!name.is_empty(), "{code}");
        assert_eq!(i18n::name(code), name);
    }
}

#[test]
fn every_language_has_the_keys_of_the_fallback() {
    let base = i18n::texts(i18n::FALLBACK).expect("fallback");
    for (code, texts) in languages() {
        let (expected, found) = (required(base), required(texts));
        let missing: Vec<&&str> = expected.difference(&found).collect();
        assert!(missing.is_empty(), "{code} lacks {missing:?}");
        let extra: Vec<&&str> = found.difference(&expected).collect();
        assert!(extra.is_empty(), "{code} has extra {extra:?}");
    }
}

#[test]
fn every_text_fills_the_same_places() {
    let base = i18n::texts(i18n::FALLBACK).expect("fallback");
    for (code, texts) in languages() {
        for (key, text) in texts {
            let Some(other) = base.get(key) else {
                continue;
            };
            let found = placeholders(text);
            assert_eq!(found, placeholders(other), "{code}: {key}");
        }
    }
}

#[test]
fn every_text_writes_the_same_formula_symbols() {
    let base = i18n::texts(i18n::FALLBACK).expect("fallback");
    let mut differences = Vec::new();
    for (code, texts) in languages() {
        for (key, text) in texts {
            let Some(other) = base.get(key) else {
                continue;
            };
            let (own, theirs) = (symbols(text), symbols(other));
            if own != theirs {
                differences.push(format!("{code}: {key}: {own:?} against {theirs:?}"));
            }
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn number_and_date_formats_are_usable() {
    for (code, texts) in languages() {
        let decimal = texts.get("format.decimal").expect("decimal");
        assert_eq!(decimal.chars().count(), 1, "{code}");
        let date = texts.get("format.date").expect("date");
        let items = chrono::format::StrftimeItems::new(date);
        let broken = |item: &chrono::format::Item| matches!(item, chrono::format::Item::Error);
        assert!(!items.clone().any(|item| broken(&item)), "{code}: {date}");
    }
}

#[test]
fn system_tags_find_their_language() {
    assert_eq!(i18n::known("de-AT"), Some("de"));
    assert_eq!(i18n::known("en_GB.UTF-8"), Some("en"));
    assert_eq!(i18n::known("EN-us"), Some("en"));
    assert_eq!(i18n::known("C"), None);
    assert_eq!(i18n::known(""), None);
}
