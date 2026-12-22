// BoltJointCheck - crates/bjc-app/src/ui/series_files.rs
// Files of a series: its projects for the queue and its table.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use bjc_core::fem::MeshLevel;

use super::files::{chosen, proposed_stem};
use crate::file_messages::{project_error, shown};
use crate::i18n::{fill, tr};
use crate::report::csv;
use crate::series::curve::Curve;
use crate::series::model::Series;
use crate::series::{projects, table};
use crate::session::Session;

/// The folder that the file dialogs start in.
fn near(session: &Session) -> Option<PathBuf> {
    let own = session.file.as_ref();
    let folder = own.and_then(|path| Some(path.parent()?.to_path_buf()));
    folder.or_else(crate::examples::existing_folder)
}

/// Asks for a folder, writes the variants there and lists them in the
/// queue. The result tells whether variants were added.
pub(super) fn add_to_queue(
    session: &mut Session,
    series: &Series,
    mesh: MeshLevel,
) -> Result<bool, String> {
    if series.calculable().is_empty() {
        return Err(tr("series.nothing").to_string());
    }
    let mut dialog = rfd::FileDialog::new().set_title(tr("series.folder"));
    if let Some(folder) = near(session) {
        dialog = dialog.set_directory(folder);
    }
    let Some(folder) = dialog.pick_folder() else {
        return Ok(false);
    };
    let stem = proposed_stem(session);
    let written = projects::write(series, &session.project(), mesh, &folder, &stem);
    let variants = written.map_err(|(path, error)| project_error(&path, &error))?;
    session.queue.add_series(variants);
    session.queue_view.shown = true;
    Ok(true)
}

/// Asks for a name and writes the table of the curve there; the result
/// tells how that went.
pub(super) fn export(session: &Session, curve: &Curve) -> Option<String> {
    let extension = csv::EXTENSION;
    let mut dialog = rfd::FileDialog::new()
        .add_filter(tr("file.filter_csv"), &[extension])
        .set_file_name(format!("{}.{extension}", tr("series.title")));
    if let Some(folder) = near(session) {
        dialog = dialog.set_directory(folder);
    }
    let path = chosen(dialog.save_file()?, &[extension])?;
    Some(match table::write(curve, &path) {
        Ok(()) => fill("series.exported", &[&shown(&path)]),
        Err(error) => format!("{}: {error}", shown(&path)),
    })
}
