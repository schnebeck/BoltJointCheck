// BoltJointCheck - crates/bjc-core/src/document.rs
// What the project file says about the document: project, part, drawing.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! These entries name the calculated joint on the report. No calculation
//! reads them.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct Document {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub project: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub part: String,
    /// Number of the drawing that shows the joint.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub drawing: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub revision: String,
    /// Name of the person who checks the calculation.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub checker: String,
}

impl Document {
    pub fn is_empty(&self) -> bool {
        *self == Document::default()
    }
}
