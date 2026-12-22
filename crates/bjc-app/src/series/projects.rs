// BoltJointCheck - crates/bjc-app/src/series/projects.rs
// The variants of a series as project files for the queue.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every series has a folder of its own, so no file of another one is
//! overwritten.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use bjc_core::calc::CalcKind;
use bjc_core::fem::MeshLevel;
use bjc_core::project::{Project, ProjectError, EXTENSION};
use serde::{Deserialize, Serialize};

use super::model::Series;
use super::words;

/// Most folders of the same name that are tried.
const MOST_FOLDERS: u32 = 1000;
/// Characters that a file name cannot have on every system.
const FORBIDDEN: &str = "/\\:*?\"<>|";

/// What makes a project of the queue part of a series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Member {
    /// Folder of the series; it tells one from another.
    pub series: PathBuf,
    /// Name of the changed value.
    pub title: String,
    pub unit: String,
    pub value: f64,
    /// The value of the joint that the series started from.
    pub present: f64,
}

fn file_name(text: &str) -> String {
    let safe = |sign: char| match sign {
        sign if sign.is_control() || FORBIDDEN.contains(sign) => '-',
        sign => sign,
    };
    text.chars().map(safe).collect()
}

/// Makes the first folder of the name that does not exist yet.
fn fresh_folder(near: &Path, name: &str) -> io::Result<PathBuf> {
    let numbered = (2..MOST_FOLDERS).map(|number| format!("{name} ({number})"));
    for name in std::iter::once(name.to_string()).chain(numbered) {
        let folder = near.join(name);
        match fs::create_dir(&folder) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            outcome => return outcome.map(|()| folder),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

/// Writes the variants that can be calculated into a new folder in `near`.
/// `base` is the project of the joint, `stem` its name.
pub fn write(
    series: &Series,
    base: &Project,
    mesh: MeshLevel,
    near: &Path,
    stem: &str,
) -> Result<Vec<(PathBuf, Member)>, (PathBuf, ProjectError)> {
    let curve = &series.curve;
    let name = file_name(&format!("{stem} - {}", curve.title));
    let folder = fresh_folder(near, &name)
        .map_err(|error| (near.join(&name), ProjectError::File(error.kind())))?;
    let mut found = Vec::new();
    for place in series.calculable() {
        let value = curve.points[place].value;
        let mut project = base.clone();
        project.joint = series.joints[place].clone();
        project.joint.fem.mesh = mesh;
        project.finite_elements = true;
        if !project.calculations.contains(&CalcKind::SingleBolt) {
            project.calculations.push(CalcKind::SingleBolt);
        }
        let own = file_name(&words::value(value, &curve.unit));
        let path = folder.join(format!("{name} {own}.{EXTENSION}"));
        project.save(&path).map_err(|error| (path.clone(), error))?;
        let member = Member {
            series: folder.clone(),
            title: curve.title.clone(),
            unit: curve.unit.clone(),
            value,
            present: curve.present,
        };
        found.push((path, member));
    }
    Ok(found)
}
