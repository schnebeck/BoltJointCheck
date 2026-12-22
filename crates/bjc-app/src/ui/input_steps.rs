// BoltJointCheck - crates/bjc-app/src/ui/input_steps.rs
// Line of the input steps with their findings; a click leads to the step.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps stand in the order in which a joint is described. A step with
//! an error or a warning carries its mark, so nobody has to scroll to find
//! what is missing.

use bjc_core::validate::{Issue, Section, Severity};
use eframe::egui::{self, Align, Color32, Id, Response, RichText, Ui};

use crate::i18n::{fill, tr};

/// The title of each step in the input, its short name in the line, and the
/// sections of the input check that belong to it.
type Step = (&'static str, &'static str, &'static [Section]);

const STEPS: [Step; 7] = [
    ("input.bodies", "steps.bodies", &[Section::Bodies]),
    ("input.materials", "steps.materials", &[]),
    (
        "input.bolts",
        "steps.bolts",
        &[Section::Bolts, Section::Fasteners],
    ),
    ("input.assembly", "steps.assembly", &[Section::Assembly]),
    ("input.loads", "steps.loads", &[Section::Loads]),
    ("input.loading", "steps.loading", &[Section::Loading]),
    ("input.calcs", "steps.calcs", &[Section::Fem]),
];

fn slot() -> Id {
    Id::unique("input_step_wanted")
}

/// Mark and color of the worst finding of a step, and the number of its
/// findings.
fn state(ui: &Ui, issues: &[Issue], sections: &[Section]) -> (usize, Option<Color32>) {
    let own = |issue: &&Issue| sections.contains(&issue.kind.section());
    let found: Vec<&Issue> = issues.iter().filter(own).collect();
    let wrong = |issue: &&Issue| issue.kind.severity() == Severity::Error;
    let color = if found.iter().any(wrong) {
        Some(ui.visuals().error_fg_color)
    } else if found.is_empty() {
        None
    } else {
        Some(ui.visuals().warn_fg_color)
    };
    (found.len(), color)
}

/// The line of the steps; it stands above the scrolled input.
pub(super) fn show(ui: &mut Ui, issues: &[Issue]) {
    ui.horizontal_wrapped(|ui| {
        for (index, (key, name, sections)) in STEPS.iter().enumerate() {
            let (count, color) = state(ui, issues, sections);
            let number = (index + 1).to_string();
            let mut caption = fill("steps.entry", &[&number, tr(name)]);
            let mut hint = tr("steps.hint").to_string();
            if count > 0 {
                caption = fill("steps.marked", &[&caption, &count.to_string()]);
                hint = fill("steps.findings", &[&count.to_string()]);
            }
            let mut text = RichText::new(caption);
            if let Some(color) = color {
                text = text.color(color);
            }
            if ui.button(text).on_hover_text(hint).clicked() {
                ui.data_mut(|data| data.insert_temp(slot(), key.to_string()));
            }
        }
    });
    ui.separator();
}

/// Whether the step was asked for in the line; the section then opens.
pub(super) fn wanted(ui: &Ui, key: &'static str) -> Option<bool> {
    let found: Option<String> = ui.data(|data| data.get_temp(slot()));
    (found.as_deref() == Some(key)).then_some(true)
}

/// Brings the title of the step to the top and forgets the wish.
pub(super) fn arrive(ui: &Ui, key: &'static str, title: &Response) {
    if wanted(ui, key).is_none() {
        return;
    }
    egui::Response::scroll_to_me(title, Some(Align::TOP));
    ui.data_mut(|data| data.remove::<String>(slot()));
}
