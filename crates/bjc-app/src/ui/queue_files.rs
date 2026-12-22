// BoltJointCheck - crates/bjc-app/src/ui/queue_files.rs
// File dialogs of the queue and the way back from its results to the window.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use bjc_core::project::{EXTENSION, READ_EXTENSIONS};
use eframe::egui::Ui;

use super::files::{chosen, note, open_path, proposed_stem};
use crate::checksum;
use crate::file_messages::{project_error, shown};
use crate::i18n::{fill, tr};
use crate::queue::plan::projects_in;
use crate::queue::{kept, overview};
use crate::report::csv;
use crate::session::Session;

/// Opens a project of the queue and shows its kept result. Without a result
/// for this input the project opens like any other.
pub(super) fn open_kept(session: &mut Session, path: &Path, file: &Path) {
    open_path(session, path);
    if session.file.as_deref() != Some(path) {
        return;
    }
    let input = checksum::whole(&session.project());
    let Ok((record, results)) = kept::read(file) else {
        return;
    };
    if Some(record.input) != input {
        return;
    }
    match results {
        Some(results) => session.restore(results),
        None if !session.fem.enabled => session.confirm(),
        None => {}
    }
}

/// Saves the input as a project of its own and lists it in the queue. The
/// open project stays the one it is.
fn add_variant(session: &mut Session) {
    let last = session.queue.plan().projects.last();
    let near = last.map(|own| own.path.clone()).or(session.file.clone());
    let folder = near.and_then(|path| path.parent().map(Path::to_path_buf));
    let folder = folder.or_else(crate::examples::existing_folder);
    let name = variant_name(&proposed_stem(session), folder.as_deref());
    let mut dialog = rfd::FileDialog::new()
        .add_filter(tr("file.filter_project"), &[EXTENSION])
        .set_title(tr("queue.variant_title"))
        .set_file_name(name);
    if let Some(folder) = folder {
        dialog = dialog.set_directory(folder);
    }
    let path = dialog.save_file();
    let Some(path) = path.and_then(|path| chosen(path, &READ_EXTENSIONS)) else {
        return;
    };
    let outcome = session.project().save(&path);
    if outcome.is_ok() {
        session.queue.add(std::slice::from_ref(&path));
    }
    let count = session.queue.entries().len().to_string();
    let text = outcome
        .map(|()| fill("queue.variant_added", &[&shown(&path), &count]))
        .map_err(|error| project_error(&path, &error));
    note(session, text);
}

/// Lists the picked project files in the queue.
pub(super) fn add_to_queue(session: &mut Session) {
    let dialog = rfd::FileDialog::new()
        .add_filter(tr("file.filter_project"), &READ_EXTENSIONS)
        .set_title(tr("queue.add_files"));
    if let Some(paths) = dialog.pick_files() {
        session.queue.add(&paths);
    }
}

/// Lists every project file of the picked folder in the queue.
pub(super) fn add_folder_to_queue(session: &mut Session) {
    let dialog = rfd::FileDialog::new().set_title(tr("queue.add_folder"));
    let Some(folder) = dialog.pick_folder() else {
        return;
    };
    let message = match projects_in(&folder) {
        Ok(paths) if paths.is_empty() => Some(fill("queue.no_projects", &[&shown(&folder)])),
        Ok(paths) => {
            session.queue.add(&paths);
            None
        }
        Err(error) => Some(format!("{}: {error}", shown(&folder))),
    };
    session.queue.message = message;
}

/// Asks for a name and writes the table of the queue there.
pub(super) fn export_queue(session: &mut Session) {
    let extension = csv::EXTENSION;
    let dialog = rfd::FileDialog::new()
        .add_filter(tr("file.filter_csv"), &[extension])
        .set_directory(session.queue.folder())
        .set_file_name(format!("{}.{extension}", tr("queue.overview")));
    let path = dialog.save_file();
    let Some(path) = path.and_then(|path| chosen(path, &[extension])) else {
        return;
    };
    let written = overview::write(&session.queue, &path);
    session.queue.message = Some(match written {
        Ok(()) => fill("queue.exported", &[&shown(&path)]),
        Err(error) => format!("{}: {error}", shown(&path)),
    });
}

/// The first name with a number that no file in `folder` has.
fn variant_name(stem: &str, folder: Option<&Path>) -> String {
    let named = |number: u32| format!("{stem} {number}.{EXTENSION}");
    let free = |name: &String| folder.is_none_or(|folder| !folder.join(name).exists());
    (2..1000).map(named).find(free).unwrap_or(named(1000))
}

/// Entries of the file menu that belong to the queue.
pub(super) fn entries(ui: &mut Ui, session: &mut Session) {
    let entry = ui.button(tr("queue.add_variant"));
    let entry = entry.on_hover_text(tr("queue.add_variant_hint"));
    if entry.clicked() {
        ui.close();
        add_variant(session);
    }
    let entry = ui.button(tr("queue.menu"));
    if entry.on_hover_text(tr("queue.menu_hint")).clicked() {
        ui.close();
        session.queue_view.shown = true;
    }
}
