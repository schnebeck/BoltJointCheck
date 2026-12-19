// BoltJointCheck - crates/bjc-app/src/author.rs
// Who makes the calculation: name, company and department for the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The entries belong to the settings of the program. They go on the
//! report and never into a project file, so a file that is passed on names
//! nobody.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Author {
    pub name: String,
    pub company: String,
    pub department: String,
}

impl Author {
    /// Company and department in one line, without the empty ones.
    pub fn office(&self) -> String {
        let parts = [self.company.trim(), self.department.trim()];
        let filled: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
        filled.join(", ")
    }
}
