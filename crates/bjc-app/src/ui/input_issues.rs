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
use crate::issue_groups::grouped;

/// One finding: its mark and its text in the colour of its severity.
pub fn line(ui: &mut Ui, issue: &Issue) {
    lines(ui, std::slice::from_ref(issue));
}

/// The findings, those with the same words once.
pub fn lines(ui: &mut Ui, issues: &[Issue]) {
    for group in grouped(issues) {
        told(ui, group.issue, &group.text());
    }
}

fn told(ui: &mut Ui, issue: &Issue, said: &str) {
    let (mark, color) = match issue.kind.severity() {
        Severity::Error => (tr("check.error"), ui.visuals().error_fg_color),
        Severity::Warning => (tr("check.warning"), ui.visuals().warn_fg_color),
    };
    let text = fill("check.finding", &[mark, said]);
    cells::formula_text(ui, &text, color);
}

/// The findings that belong to the input table `section`.
pub fn show(ui: &mut Ui, issues: &[Issue], section: Section) {
    let own = |issue: &&Issue| issue.kind.section() == section;
    let own: Vec<Issue> = issues.iter().filter(own).cloned().collect();
    lines(ui, &own);
}
