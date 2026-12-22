// BoltJointCheck - crates/bjc-app/src/ui/pattern_wizard.rs
// Wizard that builds a bolt pattern step by step with a preview.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_core::model::{Joint, Layout, LayoutKind, Pattern};
use eframe::egui::{self, Color32, Context, Id, Stroke, Ui};

use super::input_patterns::{new_pattern, switched};
use super::wizard_bolt::{self, DraftBolt};
use super::{pattern_form, pattern_preview};
use crate::i18n::{fill, tr};

/// Shade over the window behind the wizard.
const BACKDROP: Color32 = Color32::from_black_alpha(170);
const FRAME_WIDTH: f32 = 1.5;
/// Room that heading, buttons and margins of the wizard take, in points.
const WIZARD_FRAME: f32 = 150.0;
/// Least height of its fields, for a very low program window.
const LEAST_HEIGHT: f32 = 160.0;

/// The pattern under way and the table row it replaces, if any.
#[derive(Clone)]
struct Draft {
    pattern: Pattern,
    target: Option<usize>,
    bolt: DraftBolt,
}

fn slot() -> Id {
    Id::unique("pattern_wizard")
}

fn store(context: &Context, draft: Draft) {
    context.data_mut(|data| data.insert_temp(slot(), draft));
}

fn close(context: &Context) {
    context.data_mut(|data| data.remove::<Draft>(slot()));
}

/// The pattern that a new wizard starts with: a bolt circle of the fastener
/// type of the last row.
pub fn start(patterns: &[Pattern]) -> Pattern {
    let mut pattern = new_pattern(patterns);
    pattern.layout = switched(pattern.layout, LayoutKind::Circle);
    pattern
}

/// Opens the wizard for a pattern that becomes a new row.
pub fn open_new(context: &Context, joint: &Joint) {
    let pattern = start(&joint.patterns);
    let bolt = wizard_bolt::for_new(joint);
    store(
        context,
        Draft {
            pattern,
            target: None,
            bolt,
        },
    );
}

/// Opens the wizard for the pattern of the row `index`.
pub fn open_row(context: &Context, joint: &Joint, index: usize) {
    let Some(pattern) = joint.patterns.get(index).cloned() else {
        return;
    };
    let bolt = wizard_bolt::for_row(joint, index);
    store(
        context,
        Draft {
            pattern,
            target: Some(index),
            bolt,
        },
    );
}

/// Puts the pattern into its row, or behind the last row.
pub fn place(patterns: &mut Vec<Pattern>, pattern: Pattern, target: Option<usize>) {
    match target.and_then(|index| patterns.get_mut(index)) {
        Some(row) => *row = pattern,
        None => patterns.push(pattern),
    }
}

/// Replaces the row `index` by one row for every bolt of its pattern.
pub fn dissolve(patterns: &mut Vec<Pattern>, index: usize) {
    if index < patterns.len() {
        let singles = patterns[index].singles();
        patterns.splice(index..=index, singles);
    }
}

/// Puts the pattern of the draft with its bolt into the joint; the result
/// is the index of its row.
fn confirm(joint: &mut Joint, draft: Draft) -> usize {
    let defined = wizard_bolt::defined(joint, draft.target);
    let index = match draft.target {
        Some(index) if index < joint.patterns.len() => index,
        _ => joint.patterns.len(),
    };
    place(&mut joint.patterns, draft.pattern, draft.target);
    wizard_bolt::apply(joint, index, draft.bolt, defined);
    index
}

/// Draws the wizard while it is open. A confirmed pattern goes into the
/// joint with its bolt.
pub fn show(ui: &mut Ui, joint: &mut Joint) {
    let context = ui.ctx().clone();
    let stored: Option<Draft> = context.data(|data| data.get_temp(slot()));
    let Some(mut draft) = stored else {
        return;
    };
    let others: Vec<Pattern> = joint
        .patterns
        .iter()
        .enumerate()
        .filter(|(index, _)| Some(*index) != draft.target)
        .map(|(_, pattern)| pattern.clone())
        .collect();
    let mut confirmed = false;
    let mut cancelled = false;
    let mut dissolved = false;
    // The wizard lies over a dimmed window and takes all input: the table
    // behind it cannot change while a row is under way.
    let accent = ui.visuals().selection.bg_fill;
    let frame = egui::Frame::window(ui.style()).stroke(Stroke::new(FRAME_WIDTH, accent));
    let modal = egui::Modal::new(slot().with("window"))
        .frame(frame)
        .backdrop_color(BACKDROP)
        .show(&context, |ui| {
            ui.heading(tr("wizard.title"));
            ui.separator();
            let row = draft.target.unwrap_or(joint.patterns.len());
            // In a low window the fields scroll and the buttons stay in sight.
            let room = context.content_rect().height() - WIZARD_FRAME;
            let scroll = egui::ScrollArea::vertical().max_height(room.max(LEAST_HEIGHT));
            scroll.show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        pattern_form::show(ui, &mut draft.pattern);
                        ui.add_space(6.0);
                        wizard_bolt::show(ui, joint, row, &mut draft.bolt);
                    });
                    ui.vertical(|ui| {
                        let (fasteners, shown) =
                            wizard_bolt::preview(joint, &draft.pattern, &draft.bolt);
                        let around = (
                            joint.bodies.as_slice(),
                            fasteners.as_slice(),
                            others.as_slice(),
                        );
                        pattern_preview::show(ui, around, &shown);
                        let count = shown.bolts(&fasteners).len().to_string();
                        ui.weak(fill("wizard.preview", &[&count]));
                    });
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                let caption = match draft.target {
                    Some(_) => tr("wizard.apply"),
                    None => tr("wizard.add"),
                };
                confirmed = ui.button(caption).clicked();
                cancelled = ui.button(tr("wizard.cancel")).clicked();
                let whole_row = draft.target.is_some() && draft.pattern.layout != Layout::Single;
                if whole_row {
                    let button = ui.button(tr("wizard.dissolve"));
                    dissolved = button.on_hover_text(tr("wizard.dissolve_hint")).clicked();
                }
            });
        });
    // The escape key and a click beside the wizard cancel it.
    let cancelled = cancelled || modal.should_close();
    if dissolved {
        // The row takes the fields of the wizard first, then it is split.
        let index = confirm(joint, draft);
        dissolve(&mut joint.patterns, index);
        close(&context);
    } else if confirmed {
        confirm(joint, draft);
        close(&context);
    } else if !cancelled {
        store(&context, draft);
    } else {
        close(&context);
    }
}
