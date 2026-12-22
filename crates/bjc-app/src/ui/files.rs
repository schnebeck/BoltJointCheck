// BoltJointCheck - crates/bjc-app/src/ui/files.rs
// File commands of the window: open and save the input, write the report.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use bjc_core::project::{ProjectError, EXTENSION, FORMAT, READ_EXTENSIONS};
use chrono::Local;
use eframe::egui::{Button, Ui};

use crate::i18n::{fill, tr};
use crate::opening::with_extension;
use crate::report::{self, Meta, ReportError};
use crate::samples::{self, Sample};
use crate::session::{Notice, Session};
use crate::ui::unsaved_dialog;
use crate::unsaved::Pending;

const REPORT_EXTENSION: &str = "pdf";

fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn reason(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::NotFound => tr("file.reason_missing"),
        ErrorKind::PermissionDenied => tr("file.reason_denied"),
        _ => tr("file.reason_other"),
    }
}

fn project_error(path: &Path, error: &ProjectError) -> String {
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

fn report_error(path: &Path, error: &ReportError) -> String {
    match error {
        ReportError::NotConfirmed => tr("file.report_blocked").to_string(),
        ReportError::Document(detail) => fill("file.error_report", &[detail]),
        ReportError::File(kind) => fill("file.error_file", &[&shown(path), reason(*kind)]),
    }
}

/// Puts the outcome of a file action into the command bar.
fn note(session: &mut Session, outcome: Result<String, String>) {
    let (text, failed) = match outcome {
        Ok(text) => (text, false),
        Err(text) => (text, true),
    };
    session.notice = Some(Notice { text, failed });
}

/// The chosen path with its extension. The dialog has asked before it names
/// a file that exists; where the extension leads to another file that
/// exists, the question follows here. None when the answer is no.
fn chosen(path: PathBuf, extensions: &[&str]) -> Option<PathBuf> {
    let full = with_extension(&path, extensions);
    if full == path || !full.exists() {
        return Some(full);
    }
    let answer = rfd::MessageDialog::new()
        .set_title(tr("app.title"))
        .set_description(fill("file.replace_question", &[&shown(&full)]))
        .set_level(rfd::MessageLevel::Warning)
        .set_buttons(rfd::MessageButtons::YesNo)
        .show();
    (answer == rfd::MessageDialogResult::Yes).then_some(full)
}

/// File name without extension that a dialog proposes.
fn proposed_stem(session: &Session) -> String {
    let stem = session.file.as_ref().and_then(|path| path.file_stem());
    stem.map_or_else(
        || tr("file.default_name").to_string(),
        |stem| stem.to_string_lossy().into_owned(),
    )
}

/// Opens the project file at `path` and reports the outcome in the command
/// bar. The dialog, a dropped file and the file named at start take this path.
pub fn open_path(session: &mut Session, path: &Path) {
    let outcome = session.open(path);
    let text = outcome
        .map(|()| fill("file.opened", &[&shown(path)]))
        .map_err(|error| project_error(path, &error));
    note(session, text);
}

/// Lets the open dialog pick a project file and opens it.
pub(super) fn open(session: &mut Session) {
    let mut dialog = rfd::FileDialog::new().add_filter(tr("file.filter_project"), &READ_EXTENSIONS);
    // The dialog starts in the folder of the open file, before the first
    // file among the samples.
    let current = session
        .file
        .as_ref()
        .and_then(|file| file.parent())
        .filter(|parent| !parent.as_os_str().is_empty());
    let start = current
        .map(Path::to_path_buf)
        .or_else(crate::examples::existing_folder);
    if let Some(folder) = start {
        dialog = dialog.set_directory(folder);
    }
    if let Some(path) = dialog.pick_file() {
        open_path(session, &path);
    }
}

fn save_to(session: &mut Session, path: &Path) {
    let outcome = session.save(path);
    let text = outcome
        .map(|()| fill("file.saved", &[&shown(path)]))
        .map_err(|error| project_error(path, &error));
    note(session, text);
}

fn save_as(session: &mut Session) {
    let dialog = rfd::FileDialog::new()
        .add_filter(tr("file.filter_project"), &[EXTENSION])
        .set_file_name(format!("{}.{EXTENSION}", proposed_stem(session)));
    let path = dialog.save_file();
    if let Some(path) = path.and_then(|path| chosen(path, &READ_EXTENSIONS)) {
        save_to(session, &path);
    }
}

fn write_report(session: &mut Session) {
    let dialog = rfd::FileDialog::new()
        .add_filter(tr("file.filter_report"), &[REPORT_EXTENSION])
        .set_file_name(format!("{}.{REPORT_EXTENSION}", proposed_stem(session)));
    let path = dialog.save_file();
    let Some(path) = path.and_then(|path| chosen(path, &[REPORT_EXTENSION])) else {
        return;
    };
    let meta = Meta {
        file: session.file_name(),
        date: Local::now().format(tr("format.date")).to_string(),
    };
    let text = report::write(&path, session, &meta)
        .map(|()| fill("file.report_written", &[&shown(&path)]))
        .map_err(|error| report_error(&path, &error));
    note(session, text);
}

/// Saves into the project file, or asks for a name when there is none.
pub(super) fn save(session: &mut Session) {
    match session.file.clone() {
        Some(path) => save_to(session, &path),
        None => save_as(session),
    }
}

/// Loads the built-in sample and reports the outcome in the command bar.
pub(super) fn load_sample(session: &mut Session, sample: &Sample) {
    let name = tr(sample.key);
    let outcome = session.show_sample(sample);
    let text = outcome
        .map(|()| fill("file.sample_shown", &[name]))
        .map_err(|error| project_error(Path::new(name), &error));
    note(session, text);
}

/// Submenu of the built-in sample projects.
fn samples(ui: &mut Ui, session: &mut Session) {
    ui.menu_button(tr("file.samples"), |ui| {
        for sample in samples::ALL {
            if ui.button(tr(sample.key)).clicked() {
                unsaved_dialog::request(ui.ctx(), session, Pending::Sample(sample));
                ui.close();
            }
        }
    });
}

/// Entries of the file menu; each closes the menu.
pub fn entries(ui: &mut Ui, session: &mut Session) {
    if ui.button(tr("file.open")).clicked() {
        ui.close();
        unsaved_dialog::request(ui.ctx(), session, Pending::Open);
    }
    samples(ui, session);
    if ui.button(tr("file.save")).clicked() {
        ui.close();
        save(session);
    }
    if ui.button(tr("file.save_as")).clicked() {
        ui.close();
        save_as(session);
    }
    ui.separator();
    let report = ui
        .add_enabled(session.is_confirmed(), Button::new(tr("file.report")))
        .on_disabled_hover_text(tr("file.report_blocked"));
    if report.clicked() {
        ui.close();
        write_report(session);
    }
}

pub fn notice(ui: &mut Ui, session: &Session) {
    let Some(notice) = &session.notice else {
        return;
    };
    if notice.failed {
        ui.colored_label(ui.visuals().error_fg_color, &notice.text);
    } else {
        ui.weak(&notice.text);
    }
}
