// BoltJointCheck - crates/bjc-app/src/opening.rs
// Choice of the project file among files dropped on the window or named at start.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use bjc_core::project::{EXTENSION, READ_EXTENSIONS};

use crate::i18n::fill;

/// What happens with a set of dropped files.
#[derive(Debug, PartialEq, Eq)]
pub enum Choice {
    /// Nothing was dropped.
    Nothing,
    /// The first project file opens; the other files stay closed.
    Open {
        path: PathBuf,
        skipped: Vec<PathBuf>,
    },
    /// None of the files is a project file.
    Refused(Vec<PathBuf>),
}

/// True for a path with an extension of project files, in any case.
pub fn is_project(path: &Path) -> bool {
    let extension = path.extension().and_then(|extension| extension.to_str());
    let known = |extension: &str| {
        let mut all = READ_EXTENSIONS.iter();
        all.any(|one| extension.eq_ignore_ascii_case(one))
    };
    extension.is_some_and(known)
}

/// The first project file among `paths` opens, the others are named.
pub fn choose(paths: &[PathBuf]) -> Choice {
    if paths.is_empty() {
        return Choice::Nothing;
    }
    let Some(first) = paths.iter().position(|path| is_project(path)) else {
        return Choice::Refused(paths.to_vec());
    };
    let mut skipped = paths.to_vec();
    let path = skipped.remove(first);
    Choice::Open { path, skipped }
}

/// The file named on the command line: the first argument after the
/// program name. The program takes no options, so any argument is a path.
pub fn start_path<I>(arguments: I) -> Option<PathBuf>
where
    I: IntoIterator<Item = OsString>,
{
    arguments.into_iter().nth(1).map(PathBuf::from)
}

/// File names without their folders, separated by commas.
fn names(paths: &[PathBuf]) -> String {
    let name = |path: &PathBuf| {
        let name = path.file_name().unwrap_or(path.as_os_str());
        name.to_string_lossy().into_owned()
    };
    paths.iter().map(name).collect::<Vec<_>>().join(", ")
}

/// Note on the dropped files that stayed closed.
pub fn skipped_note(skipped: &[PathBuf]) -> Option<String> {
    if skipped.is_empty() {
        return None;
    }
    Some(fill("file.drop_skipped", &[&names(skipped)]))
}

/// Note on dropped files of which none is a project file.
pub fn refused_note(paths: &[PathBuf]) -> String {
    fill("file.drop_refused", &[&names(paths), EXTENSION])
}
