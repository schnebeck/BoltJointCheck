// MCalc - crates/mcalc-core/src/project.rs
// Project file: the input of a joint as a TOML document.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A project file holds the format number, the selected calculations and the
//! joint. It carries input only; results come from a calculation of the
//! loaded input. A file with another format number is rejected.

use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::calc::CalcKind;
use crate::model::Joint;

pub const FORMAT: u32 = 1;
/// File name extension without the dot.
pub const EXTENSION: &str = "mcalc";
/// Largest project file that is read, in bytes.
const SIZE_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format: u32,
    /// Calculations that run on confirmation.
    pub calculations: Vec<CalcKind>,
    pub joint: Joint,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectError {
    /// The file cannot be read or written.
    File(io::ErrorKind),
    /// The file is larger than a project file can be.
    TooLarge,
    /// The text is no project document; the detail names the place.
    Syntax(String),
    /// The document has the format number given here.
    Format(u32),
}

/// Only the format number of a document; everything else is ignored.
#[derive(Deserialize)]
struct Header {
    format: u32,
}

impl Project {
    pub fn new(joint: Joint, calculations: Vec<CalcKind>) -> Project {
        Project {
            format: FORMAT,
            calculations,
            joint,
        }
    }

    pub fn to_text(&self) -> Result<String, ProjectError> {
        toml::to_string(self).map_err(|error| ProjectError::Syntax(error.to_string()))
    }

    /// Reads a document. The format number is checked first, so that a
    /// document of another format is named as such.
    pub fn from_text(text: &str) -> Result<Project, ProjectError> {
        let syntax = |error: toml::de::Error| ProjectError::Syntax(error.to_string());
        let header: Header = toml::from_str(text).map_err(syntax)?;
        if header.format != FORMAT {
            return Err(ProjectError::Format(header.format));
        }
        toml::from_str(text).map_err(syntax)
    }

    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        let text = self.to_text()?;
        fs::write(path, text).map_err(|error| ProjectError::File(error.kind()))
    }

    pub fn load(path: &Path) -> Result<Project, ProjectError> {
        let file = |error: io::Error| ProjectError::File(error.kind());
        if fs::metadata(path).map_err(file)?.len() > SIZE_LIMIT {
            return Err(ProjectError::TooLarge);
        }
        let text = fs::read_to_string(path).map_err(file)?;
        Project::from_text(&text)
    }
}
