// MCalc - crates/mcalc-app/src/i18n.rs
// Texts of the user interface, read from the localization file.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::sync::OnceLock;

const GERMAN: &str = include_str!("../locales/de.toml");

static TEXTS: OnceLock<HashMap<String, String>> = OnceLock::new();

/// Reads a localization file into a map from key to text.
/// The key joins section and entry name with a dot.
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

pub fn german() -> HashMap<String, String> {
    parse(GERMAN)
}

/// Text for the key. A key without text shows itself, which makes it visible.
pub fn tr(key: &'static str) -> &'static str {
    let texts = TEXTS.get_or_init(german);
    texts.get(key).map(String::as_str).unwrap_or(key)
}

/// Text for the key with "{0}", "{1}", ... replaced by the arguments.
pub fn fill(key: &'static str, arguments: &[&str]) -> String {
    let mut text = tr(key).to_string();
    for (index, argument) in arguments.iter().enumerate() {
        text = text.replace(&format!("{{{index}}}"), argument);
    }
    text
}
