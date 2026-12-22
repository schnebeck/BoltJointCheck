// BoltJointCheck - crates/bjc-app/src/unsaved.rs
// Changes of the input that no project file holds yet.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The session keeps the input as it was saved, opened or loaded as a
//! sample. An input that differs from it would be lost by closing the
//! window or by loading another input; such a step waits as `Pending`
//! until the question on the unsaved changes is answered.

use std::path::PathBuf;

use crate::samples::Sample;
use crate::session::Session;

/// A step that replaces the input or ends the program.
#[derive(Debug, Clone, PartialEq)]
pub enum Pending {
    /// The window closes.
    Close,
    /// An empty input starts.
    New,
    /// The open dialog picks a project file.
    Open,
    /// Files were dropped on the window: the project file that opens and
    /// the files that stay closed.
    Dropped {
        path: PathBuf,
        skipped: Vec<PathBuf>,
    },
    /// A project of the queue opens with its result file.
    Kept { project: PathBuf, kept: PathBuf },
    /// A built-in sample is loaded.
    Sample(&'static Sample),
}

impl Session {
    /// True if the input differs from the kept one.
    pub fn modified(&self) -> bool {
        self.joint != self.kept || self.document != self.kept_document
    }

    /// Takes the input of this moment as the kept one.
    pub fn keep(&mut self) {
        self.kept.clone_from(&self.joint);
        self.kept_document.clone_from(&self.document);
    }
}
