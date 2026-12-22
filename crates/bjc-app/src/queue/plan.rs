// BoltJointCheck - crates/bjc-app/src/queue/plan.rs
// The projects of the queue and how they run, as the settings keep them.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::entry::Listed;
use crate::i18n::tr;
use crate::opening::is_project;
use crate::report::csv;
use crate::series::projects::Member;

pub const PDF: &str = "pdf";
/// Bounds of the longest calculation of one project, in seconds.
const LIMITS: [u64; 2] = [1, 24 * 3600];
/// Most project files that one folder adds.
const FOLDER_LIMIT: usize = 1000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub projects: Vec<Listed>,
    /// Folder of the results; none while the queue is empty.
    pub folder: Option<PathBuf>,
    pub pdf: bool,
    pub csv: bool,
    /// Longest calculation of one project in seconds.
    pub limit: u64,
    /// The computer stays awake while the queue calculates.
    pub awake: bool,
}

impl Default for Plan {
    fn default() -> Plan {
        Plan {
            projects: Vec::new(),
            folder: None,
            pdf: true,
            csv: true,
            limit: 3600,
            awake: true,
        }
    }
}

impl Plan {
    /// Extensions of the reports that the user wants.
    pub fn reports(&self) -> Vec<String> {
        let kinds = [(self.pdf, PDF), (self.csv, csv::EXTENSION)];
        let wanted = kinds.iter().filter(|(on, _)| *on);
        wanted.map(|(_, kind)| kind.to_string()).collect()
    }

    pub fn seconds(&self) -> u64 {
        self.limit.clamp(LIMITS[0], LIMITS[1])
    }

    /// The name of the project file; a second project of that name gets a
    /// number, so that no result replaces another one.
    fn free_name(&self, path: &Path) -> String {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let taken = |name: &str| {
            let same = |own: &Listed| own.name.to_lowercase() == name.to_lowercase();
            self.projects.iter().any(same)
        };
        let numbered = (2..).map(|number| format!("{stem} ({number})"));
        let mut names = std::iter::once(stem.to_string()).chain(numbered);
        names.find(|name| !taken(name)).unwrap_or_default()
    }

    /// Adds a project; none when it is listed already. The first one
    /// brings the folder of the results along.
    pub fn add(&mut self, path: &Path) -> Option<&Listed> {
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        if self.projects.iter().any(|own| own.path == path) {
            return None;
        }
        if self.folder.is_none() {
            let beside = path.parent().unwrap_or(Path::new(""));
            self.folder = Some(beside.join(tr("queue.folder")));
        }
        let name = self.free_name(&path);
        self.projects.push(Listed {
            path,
            name,
            member: None,
        });
        self.projects.last()
    }

    /// Adds a variant of a series.
    pub fn add_member(&mut self, path: &Path, member: Member) {
        if self.add(path).is_some() {
            if let Some(listed) = self.projects.last_mut() {
                listed.member = Some(member);
            }
        }
    }

    /// Takes a project off the list; its files stay.
    pub fn remove(&mut self, index: usize) {
        self.projects.remove(index);
        if self.projects.is_empty() {
            self.folder = None;
        }
    }
}

/// The project files of a folder in the order of their names, without
/// those of its subfolders.
pub fn projects_in(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = fs::read_dir(folder)?.take(FOLDER_LIMIT * 10);
    let paths = entries.filter_map(|entry| Some(entry.ok()?.path()));
    let own = |path: &PathBuf| path.is_file() && is_project(path);
    let mut found: Vec<PathBuf> = paths.filter(own).collect();
    found.sort();
    found.truncate(FOLDER_LIMIT);
    Ok(found)
}
