// BoltJointCheck - crates/bjc-app/src/ui/bolt_choice.rs
// Choice of the bolt of a pattern: defined in its row or as above.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A checked box defines the bolt below the row. An unchecked box uses the
//! bolt of the nearest pattern above that defines one, and names it; the
//! bolt itself is not shown again. The first row always defines its bolt.

use bjc_core::bolt_share::{own, owner, share, sources};
use bjc_core::model::Joint;
use eframe::egui::{self, Rect, Ui};

use crate::i18n::{fill, tr};

/// The pattern above `index` whose bolt an unchecked box uses.
pub fn nearest(joint: &Joint, index: usize) -> Option<usize> {
    sources(joint, index).last().copied()
}

/// The box with the name of the used bolt beside it. `source` is the
/// pattern whose bolt the row uses or would use; without one the box stays
/// checked. Returns the place of the box and the new state after a click.
pub fn pick(ui: &mut Ui, defined: bool, source: Option<&str>) -> (Rect, Option<bool>) {
    let mut checked = defined;
    let enabled = !defined || source.is_some();
    let response = ui
        .add_enabled(enabled, egui::Checkbox::without_text(&mut checked))
        .on_hover_text(tr("bolt.defined_hint"))
        .on_disabled_hover_text(tr("bolt.first_hint"));
    if !defined {
        if let Some(name) = source {
            ui.weak(fill("bolt.like", &[name]));
        }
    }
    let changed = (response.changed() && checked != defined).then_some(checked);
    (response.rect, changed)
}

/// The box of the row `index`; a click changes the joint. Returns the
/// place of the box.
pub fn show(ui: &mut Ui, joint: &mut Joint, index: usize) -> Rect {
    let used = owner(joint, index).filter(|source| *source != index);
    let defined = used.is_none();
    let source = used.or_else(|| nearest(joint, index));
    let name = source.and_then(|source| joint.patterns.get(source));
    let name = name.map(|pattern| pattern.name.clone());
    let (place, changed) = pick(ui, defined, name.as_deref());
    match changed {
        Some(true) => {
            own(joint, index);
        }
        Some(false) => {
            if let Some(source) = source {
                share(joint, index, source);
            }
        }
        None => {}
    }
    place
}
