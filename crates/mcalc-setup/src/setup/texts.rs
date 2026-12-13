// l10n: de
// MCalc - crates/mcalc-setup/src/setup/texts.rs
// Texts of the installer dialogs.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io;
use std::path::Path;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const TITLE: &str = "MCalc einrichten";

pub const FILE_TYPE_NAME: &str = "MCalc-Projekt";

pub const NO_USER_FOLDER: &str =
    "Der Ordner für Programme und Daten dieses Benutzers ist nicht bekannt.";

pub const PROGRAM_RUNNING: &str =
    "MCalc läuft noch. Bitte MCalc schließen und die Einrichtung erneut starten.";

pub const UNINSTALL_QUESTION: &str = "MCalc von diesem Rechner entfernen?\n\n\
    Der Ordner „MCalc“ in Ihren Dokumenten mit den Beispielen und Ihre \
    Projektdateien bleiben erhalten.";

pub const UNINSTALLED: &str = "MCalc ist entfernt.";

pub fn install_question(folder: &Path) -> String {
    format!(
        "MCalc {VERSION} für diesen Benutzer installieren?\n\n\
         Programm: {}\n\
         Beispiele: Ordner „MCalc“ in Ihren Dokumenten\n\n\
         Dazu kommen ein Eintrag im Startmenü und die Zuordnung der \
         Projektdateien (.mcalc) zu MCalc. Administratorrechte sind nicht \
         nötig. Eine vorhandene Installation wird ersetzt, die Beispiele \
         werden auf den Stand dieser Version gebracht.",
        folder.display()
    )
}

pub fn installed(folder: &Path, examples: &str) -> String {
    format!(
        "MCalc {VERSION} ist installiert.\n\n\
         Programm: {}\n\
         Beispiele: {examples}\n\n\
         Start über das Startmenü oder per Doppelklick auf eine \
         .mcalc-Datei. Entfernen über Einstellungen › Apps.",
        folder.display()
    )
}

pub fn not_written(path: &Path, error: &io::Error) -> String {
    format!("{} ließ sich nicht schreiben: {error}", path.display())
}

pub fn not_removed(path: &Path, error: &io::Error) -> String {
    format!("{} ließ sich nicht löschen: {error}", path.display())
}

pub fn not_found(name: &str, error: &io::Error) -> String {
    format!("{name} wurde nicht gefunden: {error}")
}

pub fn examples_failed(detail: &str) -> String {
    format!("Die Beispiele ließen sich nicht ablegen: {detail}")
}

pub fn link_failed(detail: &str) -> String {
    format!("Der Eintrag im Startmenü ließ sich nicht anlegen: {detail}")
}

pub fn registry_failed(error: &io::Error) -> String {
    format!("Die Zuordnung der .mcalc-Dateien ließ sich nicht eintragen: {error}")
}
