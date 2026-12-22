// BoltJointCheck - crates/bjc-app/src/examples.rs
// Folder of the sample files on disk and the command that writes them there.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The samples are built into the program. Started with [`FLAG`], the
//! program writes them as project files into the folder `BoltJointCheck/<samples>`
//! of the user's documents and prints that folder; the installer calls it
//! so. The open dialog starts in this folder when it exists.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::i18n::tr;
use crate::samples;

/// Command line flag that writes the samples and ends the program.
pub const FLAG: &str = "--write-examples";

/// Folder of the program in the user's documents.
const PROGRAM_FOLDER: &str = "BoltJointCheck";

/// Exit status when the user's documents folder is unknown.
const NO_FOLDER: i32 = 2;

/// Exit status when a file could not be written.
const NOT_WRITTEN: i32 = 3;

/// Whether the command line asks for the samples to be written.
pub fn requested<I>(arguments: I) -> bool
where
    I: IntoIterator<Item = std::ffi::OsString>,
{
    arguments.into_iter().any(|argument| argument == FLAG)
}

/// Folder of the program in the user's documents.
pub fn program_folder() -> Option<PathBuf> {
    Some(dirs::document_dir()?.join(PROGRAM_FOLDER))
}

/// Folder of the sample files: `BoltJointCheck/<samples>` in the user's documents.
pub fn folder() -> Option<PathBuf> {
    Some(program_folder()?.join(tr("file.samples")))
}

/// The folder of the sample files when it exists, as start of the open dialog.
pub fn existing_folder() -> Option<PathBuf> {
    folder().filter(|folder| folder.is_dir())
}

/// Writes every sample into `folder` that it lacks. A file that lies there
/// may hold changes of the user and stays; the program itself has every
/// sample as it is.
pub fn write_into(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    for sample in samples::ALL {
        let path = folder.join(sample.file);
        if !path.exists() {
            fs::write(path, sample.localized())?;
        }
    }
    Ok(())
}

/// Writes the samples into their folder, prints the folder and returns the
/// exit status of the program.
pub fn write_known() -> i32 {
    let Some(folder) = folder() else {
        eprintln!("documents folder unknown");
        return NO_FOLDER;
    };
    match write_into(&folder) {
        Ok(()) => {
            println!("{}", folder.display());
            0
        }
        Err(error) => {
            eprintln!("{}: {error}", folder.display());
            NOT_WRITTEN
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_every_sample_once() {
        let folder = std::env::temp_dir().join("boltjointcheck-examples-test");
        let _ = fs::remove_dir_all(&folder);
        write_into(&folder).expect("samples written");
        let count = fs::read_dir(&folder).expect("folder").count();
        assert_eq!(count, samples::ALL.len());
        for sample in samples::ALL {
            let text = fs::read_to_string(folder.join(sample.file)).expect("file");
            assert_eq!(text, sample.localized());
        }
        let first = folder.join(samples::ALL[0].file);
        fs::write(&first, "changed").expect("changed sample");
        write_into(&folder).expect("samples written");
        assert_eq!(fs::read_to_string(&first).expect("file"), "changed");
        fs::remove_dir_all(&folder).expect("cleaned");
    }

    #[test]
    fn flag_is_found_among_arguments() {
        let given = ["boltjointcheck", FLAG].map(std::ffi::OsString::from);
        assert!(requested(given));
        let plain = ["boltjointcheck", "my-joint.bjc"].map(std::ffi::OsString::from);
        assert!(!requested(plain));
    }
}
