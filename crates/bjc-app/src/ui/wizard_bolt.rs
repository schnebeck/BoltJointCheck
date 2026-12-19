// BoltJointCheck - crates/bjc-app/src/ui/wizard_bolt.rs
// The bolt of the pattern that the wizard builds.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The wizard works on a draft: a bolt of its own is a draft type that goes
//! into the joint only with the pattern. A row that defined its bolt keeps
//! its type and takes the values of the draft, so the rows that use it
//! from below keep it as well.

use bjc_core::bolt_share::{owner, owns, prune};
use bjc_core::fastener::Fastener;
use bjc_core::model::{Joint, Pattern};
use eframe::egui::Ui;

use super::{bolt_choice, bolt_line, cells};
use crate::i18n::tr;

#[derive(Clone, Debug)]
pub enum DraftBolt {
    Own(Box<Fastener>),
    /// The bolt of the pattern with this index.
    Like(usize),
}

/// The bolt that a new pattern starts with: the one of the last row, or a
/// bolt of its own in a joint without rows.
pub fn for_new(joint: &Joint) -> DraftBolt {
    let last = joint.patterns.len().checked_sub(1);
    match last.and_then(|index| owner(joint, index)) {
        Some(source) => DraftBolt::Like(source),
        None => DraftBolt::Own(Box::new(
            joint.fasteners.first().cloned().unwrap_or_default(),
        )),
    }
}

/// The bolt of the row `index` as the draft starts.
pub fn for_row(joint: &Joint, index: usize) -> DraftBolt {
    match owner(joint, index) {
        Some(source) if source != index => DraftBolt::Like(source),
        _ => {
            let kind = joint.patterns.get(index).map_or(0, |row| row.fastener);
            DraftBolt::Own(Box::new(
                joint.fasteners.get(kind).cloned().unwrap_or_default(),
            ))
        }
    }
}

/// The box that defines the bolt and, for a bolt of its own, its line.
/// `row` is the index the pattern has or gets.
pub fn show(ui: &mut Ui, joint: &Joint, row: usize, bolt: &mut DraftBolt) {
    let defined = matches!(bolt, DraftBolt::Own(_));
    let source = match bolt {
        DraftBolt::Like(source) => Some(*source),
        DraftBolt::Own(_) => bolt_choice::nearest(joint, row),
    };
    let name = source.and_then(|source| joint.patterns.get(source));
    let name = name.map(|pattern| pattern.name.clone());
    ui.horizontal(|ui| {
        cells::formula(ui, tr("bolt.wizard"));
        match bolt_choice::pick(ui, defined, name.as_deref()).1 {
            Some(true) => *bolt = for_row_own(joint, bolt),
            Some(false) => {
                if let Some(source) = source {
                    *bolt = DraftBolt::Like(source);
                }
            }
            None => {}
        }
    });
    if let DraftBolt::Own(fastener) = bolt {
        bolt_line::show(ui, fastener);
    }
}

/// A bolt of its own that starts as a copy of the bolt used so far.
fn for_row_own(joint: &Joint, bolt: &DraftBolt) -> DraftBolt {
    let used = match bolt {
        DraftBolt::Like(source) => joint.patterns.get(*source).map(|row| row.fastener),
        DraftBolt::Own(fastener) => return DraftBolt::Own(fastener.clone()),
    };
    let kind = used.and_then(|kind| joint.fasteners.get(kind)).cloned();
    DraftBolt::Own(Box::new(kind.unwrap_or_default()))
}

/// The types and the pattern that the preview draws: a bolt of its own
/// joins the types for the moment.
pub fn preview(joint: &Joint, pattern: &Pattern, bolt: &DraftBolt) -> (Vec<Fastener>, Pattern) {
    let mut fasteners = joint.fasteners.clone();
    let mut pattern = pattern.clone();
    match bolt {
        DraftBolt::Own(fastener) => {
            fasteners.push(Fastener::clone(fastener));
            pattern.fastener = fasteners.len() - 1;
        }
        DraftBolt::Like(source) => {
            let kind = joint.patterns.get(*source).map(|row| row.fastener);
            pattern.fastener = kind.unwrap_or(pattern.fastener);
        }
    }
    (fasteners, pattern)
}

/// A name for a new type that no other type has.
fn free_name(joint: &Joint, name: &str) -> String {
    let taken = |candidate: &str| joint.fasteners.iter().any(|kind| kind.name == candidate);
    if !taken(name) {
        return name.to_string();
    }
    let last = joint.fasteners.len() + 2;
    (2..=last)
        .map(|number| format!("{name} ({number})"))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| format!("{name} ({last})"))
}

/// Gives the row `index` its bolt. `defined` tells whether the row defined
/// its bolt before the wizard placed the pattern.
pub fn apply(joint: &mut Joint, index: usize, bolt: DraftBolt, defined: bool) {
    if index >= joint.patterns.len() {
        return;
    }
    match bolt {
        DraftBolt::Own(fastener) if defined => {
            let kind = joint.patterns[index].fastener;
            if let Some(stored) = joint.fasteners.get_mut(kind) {
                *stored = *fastener;
            }
        }
        DraftBolt::Own(fastener) => {
            let name = free_name(joint, &fastener.name);
            joint.fasteners.push(Fastener { name, ..*fastener });
            joint.patterns[index].fastener = joint.fasteners.len() - 1;
        }
        DraftBolt::Like(source) => {
            if let Some(kind) = joint.patterns.get(source).map(|row| row.fastener) {
                joint.patterns[index].fastener = kind;
            }
        }
    }
    prune(joint);
}

/// Whether the row `target` defines its bolt; false for a new row.
pub fn defined(joint: &Joint, target: Option<usize>) -> bool {
    target.is_some_and(|index| owns(joint, index))
}
