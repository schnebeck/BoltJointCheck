// BoltJointCheck - crates/bjc-app/src/file_messages.rs
// Words for what goes wrong with a project file or a report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::ErrorKind;
use std::path::Path;

use bjc_core::project::{ProjectError, FORMAT};

use crate::i18n::{fill, tr};
use crate::report::ReportError;

pub fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn reason(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::NotFound => tr("file.reason_missing"),
        ErrorKind::PermissionDenied => tr("file.reason_denied"),
        _ => tr("file.reason_other"),
    }
}

pub fn project_error(path: &Path, error: &ProjectError) -> String {
    let name = shown(path);
    match error {
        ProjectError::File(kind) => fill("file.error_file", &[&name, reason(*kind)]),
        ProjectError::TooLarge => fill("file.error_large", &[&name]),
        ProjectError::Syntax(detail) => fill("file.error_syntax", &[&name, detail]),
        ProjectError::Unknown(detail) => fill("file.error_unknown", &[&name, detail]),
        ProjectError::Number(key) => fill("file.error_number", &[&name, key]),
        ProjectError::Format(found) => {
            let numbers = [found.to_string(), FORMAT.to_string()];
            fill("file.error_format", &[&name, &numbers[0], &numbers[1]])
        }
    }
}

pub fn report_error(path: &Path, error: &ReportError) -> String {
    match error {
        ReportError::NotConfirmed => tr("file.report_blocked").to_string(),
        ReportError::Document(detail) => fill("file.error_report", &[detail]),
        ReportError::File(kind) => fill("file.error_file", &[&shown(path), reason(*kind)]),
    }
}
