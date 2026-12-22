// BoltJointCheck - crates/bjc-app/src/session_files.rs
// Project files and samples of the working state.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use bjc_core::document::Document;
use bjc_core::model::Joint;
use bjc_core::project::{Project, ProjectError};

use crate::samples::Sample;
use crate::session::Session;

impl Session {
    /// Loads a sample with its selection of calculations. The input no
    /// longer belongs to a file, so that saving asks for a name.
    pub fn show_sample(&mut self, sample: &Sample) -> Result<(), ProjectError> {
        let project = sample.project()?;
        self.joint = project.joint;
        self.document = project.document;
        for selection in &mut self.selections {
            selection.enabled = project.calculations.contains(&selection.kind);
        }
        self.file = None;
        self.keep();
        Ok(())
    }

    /// Starts an empty project that belongs to no file yet.
    pub fn start_new(&mut self) {
        self.joint = Joint::default();
        self.document = Document::default();
        self.checked = None;
        self.file = None;
        self.notice = None;
        self.begin();
    }

    /// The input as a project document.
    pub fn project(&self) -> Project {
        let enabled = self.selections.iter().filter(|selection| selection.enabled);
        let kinds = enabled.map(|selection| selection.kind).collect();
        let mut project = Project::new(self.joint.clone(), kinds);
        project.document = self.document.clone();
        project.finite_elements = self.fem.enabled;
        project
    }

    pub fn save(&mut self, path: &Path) -> Result<(), ProjectError> {
        self.project().save(path)?;
        self.file = Some(path.to_path_buf());
        self.keep();
        Ok(())
    }

    /// Replaces the input by the one of the project file. The confirmation
    /// belongs to the replaced input and is dropped.
    pub fn open(&mut self, path: &Path) -> Result<(), ProjectError> {
        let project = Project::load(path)?;
        self.take(project, path);
        Ok(())
    }

    /// Replaces the input by a project that was read from `path`.
    pub fn take(&mut self, project: Project, path: &Path) {
        self.joint = project.joint;
        self.document = project.document;
        for selection in &mut self.selections {
            selection.enabled = project.calculations.contains(&selection.kind);
        }
        self.fem.enabled = project.finite_elements;
        self.checked = None;
        self.file = Some(path.to_path_buf());
        // The steps start anew: an undo must not put the input of another
        // file under the name of this one.
        self.begin();
    }

    /// Name of the project file without its folders.
    pub fn file_name(&self) -> Option<String> {
        let name = self.file.as_ref()?.file_name()?;
        Some(name.to_string_lossy().into_owned())
    }
}
