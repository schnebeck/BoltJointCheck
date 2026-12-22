// BoltJointCheck - crates/bjc-app/src/queue/entry.rs
// One project of the queue: its file, its input and its result.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use bjc_core::coverage::covered;
use bjc_core::fem::MeshLevel;
use bjc_core::model::Joint;
use bjc_core::project::Project;
use bjc_core::validate::{blocks_fem, has_errors, validate, Issue};
use serde::{Deserialize, Serialize};

use super::job::report_path;
use super::kept::{self, Ending, Record};
use crate::checksum;
use crate::file_messages::project_error;
use crate::messages::issue_text;
use crate::series::projects::Member;

/// A project of the queue as the settings keep it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Listed {
    pub path: PathBuf,
    /// Name of the result files without extension.
    pub name: String,
    /// Set for a variant of a series.
    #[serde(default)]
    pub member: Option<Member>,
}

/// What distributes the loads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Model,
    Elements(MeshLevel),
}

/// What a look into the project file shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// Digest of the project; empty for a file that cannot be read.
    pub input: String,
    pub method: Option<Method>,
    /// The more, the longer the calculation takes.
    pub effort: u8,
    /// The runs that back up the result take the other mesh as well.
    pub both_meshes: bool,
    /// Why the project cannot be calculated.
    pub fault: Option<String>,
}

/// Time of the last change and size of a file.
type Stamp = Option<(SystemTime, u64)>;

fn stamp(path: &Path) -> Stamp {
    let facts = fs::metadata(path).ok()?;
    Some((facts.modified().ok()?, facts.len()))
}

fn fault(issues: &[Issue], elements: bool) -> Option<String> {
    let held = has_errors(issues) || (elements && blocks_fem(issues));
    let holding = |issue: &&Issue| blocks_fem(std::slice::from_ref(*issue));
    let texts = issues.iter().filter(holding).map(issue_text);
    held.then(|| texts.collect::<Vec<_>>().join("\n"))
}

/// The mesh of a joint outside the model calculation is not the only one:
/// the runs that back it up take the other one as well.
fn effort(joint: &Joint, method: Method) -> u8 {
    match method {
        Method::Model => 0,
        Method::Elements(MeshLevel::Coarse) if covered(joint) => 1,
        Method::Elements(_) => 2,
    }
}

/// Reads the project and checks its input.
pub fn look(path: &Path) -> Look {
    let project = match Project::load(path) {
        Ok(project) => project,
        Err(error) => {
            return Look {
                input: String::new(),
                method: None,
                effort: 0,
                both_meshes: false,
                fault: Some(project_error(path, &error)),
            }
        }
    };
    let joint = &project.joint;
    let elements = project.finite_elements || !covered(joint);
    let method = match elements {
        true => Method::Elements(joint.fem.mesh),
        false => Method::Model,
    };
    Look {
        input: checksum::whole(&project).unwrap_or_default(),
        method: Some(method),
        effort: effort(joint, method),
        both_meshes: elements && !covered(joint),
        fault: fault(&validate(joint), elements),
    }
}

/// Where a project stands while it is not calculated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// The input holds the calculation back.
    Fault,
    Open,
    /// The result belongs to another input or another program.
    Stale,
    Done(Ending),
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub listed: Listed,
    pub look: Look,
    pub record: Option<Record>,
    stamp: Stamp,
}

impl Entry {
    pub fn new(listed: Listed, folder: &Path) -> Entry {
        let mut entry = Entry {
            stamp: stamp(&listed.path),
            look: look(&listed.path),
            listed,
            record: None,
        };
        entry.read_record(folder);
        entry
    }

    /// The result file in the folder of the results.
    pub fn kept(&self, folder: &Path) -> PathBuf {
        folder.join(format!("{}.{}", self.listed.name, kept::EXTENSION))
    }

    pub fn read_record(&mut self, folder: &Path) {
        self.record = kept::read_record(&self.kept(folder)).ok();
    }

    /// Looks again when the project file has changed.
    pub fn refresh(&mut self) {
        let stamp = stamp(&self.listed.path);
        if stamp != self.stamp {
            self.stamp = stamp;
            self.look = look(&self.listed.path);
        }
    }

    /// The record that belongs to the input as it is.
    pub fn valid(&self) -> Option<&Record> {
        let fits =
            |record: &&Record| record.input == self.look.input && record.program == kept::program();
        self.record.as_ref().filter(fits)
    }

    pub fn standing(&self) -> Standing {
        if self.look.fault.is_some() {
            return Standing::Fault;
        }
        match (&self.record, self.valid()) {
            (_, Some(record)) => Standing::Done(record.ending),
            (Some(_), None) => Standing::Stale,
            (None, None) => Standing::Open,
        }
    }

    /// The report with this extension, if it belongs to the valid record.
    pub fn report(&self, folder: &Path, extension: &str) -> Option<PathBuf> {
        let record = self.valid()?;
        let listed = record.reports.iter().any(|own| own == extension);
        let path = report_path(&self.kept(folder), extension);
        (listed && path.is_file()).then_some(path)
    }

    /// Whether a calculation has something to do: a result or one of the
    /// `reports` is missing.
    pub fn is_open(&self, folder: &Path, reports: &[String]) -> bool {
        match self.standing() {
            Standing::Fault => false,
            Standing::Open | Standing::Stale => true,
            Standing::Done(Ending::TimeOver | Ending::Broken) => true,
            Standing::Done(_) => {
                let missing = |extension: &String| self.report(folder, extension).is_none();
                reports.iter().any(missing)
            }
        }
    }
}
