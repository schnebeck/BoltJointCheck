// BoltJointCheck - crates/bjc-core/src/project.rs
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
use crate::document::Document;
use crate::model::Joint;
use crate::replace_file::replace_file;

pub const FORMAT: u32 = 1;
/// File name extension without the dot.
pub const EXTENSION: &str = "bjc";
/// Extensions of the files that open; MCalc, the versions 1.x, writes the
/// second one in the same format.
pub const READ_EXTENSIONS: [&str; 2] = [EXTENSION, "mcalc"];
/// Largest project file that is read, in bytes.
const SIZE_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub format: u32,
    /// Calculations that run on confirmation.
    pub calculations: Vec<CalcKind>,
    /// The finite element calculation distributes the loads; without the
    /// entry rigid body mechanics does.
    #[serde(default, skip_serializing_if = "is_off")]
    pub finite_elements: bool,
    /// What names the joint on the report.
    #[serde(default, skip_serializing_if = "Document::is_empty")]
    pub document: Document,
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
    /// The number under the key given here is `nan` or `inf`.
    Number(String),
    /// The document holds entries that this program does not know, as the
    /// file of a later version can; the detail names them and the place.
    /// Reading on without them would calculate another joint.
    Unknown(String),
}

fn is_off(switch: &bool) -> bool {
    !switch
}

/// Key of the first number in `table` that is not finite, with the keys of
/// the tables around it in front, joined by dots.
fn not_finite(table: &toml::Table) -> Option<String> {
    let mut entries = table.iter();
    entries.find_map(|(key, value)| not_finite_under(key, value))
}

fn not_finite_under(key: &str, value: &toml::Value) -> Option<String> {
    match value {
        toml::Value::Float(number) if !number.is_finite() => Some(key.to_string()),
        toml::Value::Array(items) => items.iter().find_map(|item| not_finite_under(key, item)),
        toml::Value::Table(table) => {
            let inner = not_finite(table)?;
            Some(format!("{key}.{inner}"))
        }
        _ => None,
    }
}

/// The error of a document whose text is sound but does not fit.
fn unread(error: toml::de::Error) -> ProjectError {
    let detail = error.to_string();
    let unknown = ["unknown field", "unexpected keys", "unknown variant"];
    if unknown.iter().any(|mark| detail.contains(mark)) {
        ProjectError::Unknown(detail)
    } else {
        ProjectError::Syntax(detail)
    }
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
            finite_elements: false,
            document: Document::default(),
            joint,
        }
    }

    pub fn to_text(&self) -> Result<String, ProjectError> {
        toml::to_string(self).map_err(|error| ProjectError::Syntax(error.to_string()))
    }

    /// Reads a document. The format number is checked first, so that a
    /// document of another format is named as such. A number that is not
    /// finite is no input: no calculation has a result with it. A groove
    /// that follows its ring takes the sizes of the norm, whatever the
    /// document holds for them.
    pub fn from_text(text: &str) -> Result<Project, ProjectError> {
        let syntax = |error: toml::de::Error| ProjectError::Syntax(error.to_string());
        let header: Header = toml::from_str(text).map_err(syntax)?;
        if header.format != FORMAT {
            return Err(ProjectError::Format(header.format));
        }
        let document: toml::Table = toml::from_str(text).map_err(syntax)?;
        if let Some(key) = not_finite(&document) {
            return Err(ProjectError::Number(key));
        }
        let mut project: Project = toml::from_str(text).map_err(unread)?;
        let bodies = project.joint.bodies.iter_mut();
        for groove in bodies.filter_map(|body| body.groove.as_mut()) {
            groove.fit();
        }
        Ok(project)
    }

    /// Writes the document. The file at `path` stays whole when the writing
    /// fails halfway.
    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        let text = self.to_text()?;
        replace_file(path, text.as_bytes()).map_err(|error| ProjectError::File(error.kind()))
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
