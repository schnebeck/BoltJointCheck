// BoltJointCheck - crates/bjc-l10n/src/lib.rs
// Texts of the user interface in the language the user reads.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Each language is one file `locales/<code>.toml`: sections of entries,
//! a key joins section and entry name with a dot. The section `[language]`
//! names the language in its own words. One language is current for the
//! whole program; a key that it lacks shows the text of [`FALLBACK`], a key
//! without any text shows itself.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

/// Language of a key that the current language lacks, and of a system whose
/// language has no file.
pub const FALLBACK: &str = "en";

/// Language until the program chooses one: the one its tests read.
const START: &str = "de";

/// Environment variable that sets the language of one start.
pub const OVERRIDE: &str = "BJC_LANGUAGE";

/// Key of the name of a language in its own words.
const NAME_KEY: &str = "language.name";

static TEXTS: OnceLock<Vec<HashMap<String, String>>> = OnceLock::new();
static CURRENT: AtomicUsize = AtomicUsize::new(usize::MAX);

/// Reads a localization file into a map from key to text.
pub fn parse(source: &str) -> HashMap<String, String> {
    let document: toml::Table = source.parse().expect("localization file is valid TOML");
    let mut texts = HashMap::new();
    for (section, entries) in &document {
        let Some(entries) = entries.as_table() else {
            continue;
        };
        for (name, value) in entries {
            if let Some(text) = value.as_str() {
                texts.insert(format!("{section}.{name}"), text.to_string());
            }
        }
    }
    texts
}

fn all() -> &'static [HashMap<String, String>] {
    TEXTS.get_or_init(|| SOURCES.iter().map(|(_, source)| parse(source)).collect())
}

fn index(code: &str) -> Option<usize> {
    SOURCES.iter().position(|(known, _)| *known == code)
}

/// Codes of the languages, ordered.
pub fn codes() -> Vec<&'static str> {
    SOURCES.iter().map(|(code, _)| *code).collect()
}

/// Name of the language in its own words; the code when the file names none.
pub fn name(code: &str) -> &str {
    let Some(at) = index(code) else {
        return code;
    };
    all()[at]
        .get(NAME_KEY)
        .map_or(SOURCES[at].0, String::as_str)
}

/// All texts of one language.
pub fn texts(code: &str) -> Option<&'static HashMap<String, String>> {
    index(code).map(|at| &all()[at])
}

/// The code of the language that is known under `tag`, such as `de-AT`
/// or `en_GB.UTF-8`: its first part, in any case.
pub fn known(tag: &str) -> Option<&'static str> {
    let first = tag.split(['-', '_', '.', '@']).next()?.to_ascii_lowercase();
    index(&first).map(|at| SOURCES[at].0)
}

/// The first language of the system's list that has a file.
pub fn system() -> Option<&'static str> {
    sys_locale::get_locales().find_map(|tag| known(&tag))
}

/// The language of this start: the environment variable, else the stored
/// choice, else the system's language, else [`FALLBACK`].
pub fn choose(stored: Option<&str>) -> &'static str {
    let wanted = std::env::var(OVERRIDE).ok();
    let given = wanted.as_deref().and_then(known);
    given
        .or_else(|| stored.and_then(known))
        .or_else(system)
        .unwrap_or(FALLBACK)
}

/// Makes `code` the current language. Returns false for an unknown code.
pub fn set(code: &str) -> bool {
    let Some(at) = index(code) else {
        return false;
    };
    CURRENT.store(at, Ordering::Relaxed);
    true
}

/// Code of the current language.
pub fn current() -> &'static str {
    let at = CURRENT.load(Ordering::Relaxed);
    match SOURCES.get(at) {
        Some((code, _)) => code,
        None => START,
    }
}

/// Text for a key built at run time, in the current language or else in
/// [`FALLBACK`]; none when no language has one.
pub fn find(key: &str) -> Option<&'static str> {
    let texts = all();
    let own = index(current()).and_then(|at| texts[at].get(key));
    let fallback = || index(FALLBACK).and_then(|at| texts[at].get(key));
    own.or_else(fallback).map(String::as_str)
}

/// Text for the key in the current language.
pub fn tr(key: &'static str) -> &'static str {
    find(key).unwrap_or(key)
}

/// Text for the key with "{0}", "{1}", ... replaced by the arguments.
pub fn fill(key: &'static str, arguments: &[&str]) -> String {
    filled(tr(key), arguments)
}

/// The place of the argument at the start of `text`, such as "{1}", and
/// what follows it.
fn place(text: &str) -> Option<(usize, &str)> {
    let (digits, rest) = text.strip_prefix('{')?.split_once('}')?;
    digits.parse().ok().map(|index| (index, rest))
}

/// `text` with its places filled. The arguments are words of the user, too:
/// braces in them stay as they are.
pub fn filled(text: &str, arguments: &[&str]) -> String {
    let mut found = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        found.push_str(&rest[..start]);
        rest = &rest[start..];
        let known = place(rest).and_then(|(index, after)| Some((arguments.get(index)?, after)));
        let (piece, after) = known.map_or((&rest[..1], &rest[1..]), |(word, after)| (*word, after));
        found.push_str(piece);
        rest = after;
    }
    found.push_str(rest);
    found
}
