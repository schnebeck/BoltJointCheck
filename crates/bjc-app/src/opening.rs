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
use std::process::{Command, Stdio};
use std::sync::OnceLock;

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

/// True for a path with one of the extensions, in any case.
fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    let own = path.extension().and_then(|own| own.to_str());
    let known = |own: &str| extensions.iter().any(|one| own.eq_ignore_ascii_case(one));
    own.is_some_and(known)
}

/// True for a path with an extension of project files, in any case.
pub fn is_project(path: &Path) -> bool {
    has_extension(path, &READ_EXTENSIONS)
}

/// The path with the first of the extensions behind its name, unless it has
/// one of them. A point elsewhere in the name, as in "M12x1.5", starts none.
pub fn with_extension(path: &Path, extensions: &[&str]) -> PathBuf {
    let Some(first) = extensions
        .first()
        .filter(|_| !has_extension(path, extensions))
    else {
        return path.to_path_buf();
    };
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(first);
    path.with_file_name(name)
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

/// The file of this program, which also runs the calculations of the queue.
pub fn own_program() -> &'static Path {
    static PROGRAM: OnceLock<PathBuf> = OnceLock::new();
    PROGRAM.get_or_init(|| std::env::current_exe().unwrap_or_default())
}

/// Shows a file or a folder with the program that the desktop has for it.
pub fn show_outside(path: &Path) -> std::io::Result<()> {
    let opener = match std::env::consts::OS {
        "windows" => "explorer",
        "macos" => "open",
        _ => "xdg-open",
    };
    let mut command = Command::new(opener);
    command.arg(path).stdin(Stdio::null());
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = command.spawn()?;
    // Waiting in a thread leaves no ended process behind.
    std::thread::spawn(move || child.wait());
    Ok(())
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
