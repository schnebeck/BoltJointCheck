// BoltJointCheck - crates/bjc-app/src/ui/input_issues.rs
// Findings of the plausibility checks, shown beside the input they concern.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::validate::{Issue, Section, Severity};
use eframe::egui::Ui;

use super::cells;
use crate::i18n::{fill, tr};
use crate::messages::issue_text;

/// One finding: its mark and its text in the colour of its severity.
pub fn line(ui: &mut Ui, issue: &Issue) {
    let (mark, color) = match issue.kind.severity() {
        Severity::Error => (tr("check.error"), ui.visuals().error_fg_color),
        Severity::Warning => (tr("check.warning"), ui.visuals().warn_fg_color),
    };
    let text = fill("check.finding", &[mark, &issue_text(issue)]);
    cells::formula_text(ui, &text, color);
}

/// The findings that belong to the input table `section`.
pub fn show(ui: &mut Ui, issues: &[Issue], section: Section) {
    let own = |issue: &&Issue| issue.kind.section() == section;
    for issue in issues.iter().filter(own) {
        line(ui, issue);
    }
}
