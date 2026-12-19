// BoltJointCheck - crates/bjc-l10n/build.rs
// Lists the localization files of the workspace for the library.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every file `locales/<code>.toml` at the top of the workspace becomes one
//! language, ordered by its code. A new file is a new language; no line of
//! the program names it.

use std::fs;
use std::path::PathBuf;

/// Upper bound of languages, so that a wrong folder shows at once.
const MAX_LANGUAGES: usize = 64;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("manifest folder"));
    let folder = manifest.join("../../locales");
    println!("cargo:rerun-if-changed={}", folder.display());
    let mut files: Vec<PathBuf> = fs::read_dir(&folder)
        .expect("folder locales is readable")
        .map(|entry| entry.expect("entry of locales").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "toml")
        })
        .collect();
    files.sort();
    assert!(
        !files.is_empty(),
        "no localization file in {}",
        folder.display()
    );
    assert!(
        files.len() <= MAX_LANGUAGES,
        "more localization files than expected"
    );
    let mut code = String::from("/// Code and text of every localization file.\n");
    code.push_str(&format!(
        "const SOURCES: [(&str, &str); {}] = [\n",
        files.len()
    ));
    for path in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let language = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("file name");
        let full = fs::canonicalize(path).expect("file path");
        code.push_str(&format!(
            "    ({language:?}, include_str!({:?})),\n",
            full.display().to_string()
        ));
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("output folder"));
    fs::write(out.join("locales.rs"), code).expect("list of languages written");
}
