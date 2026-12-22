// BoltJointCheck - crates/bjc-app/src/ui/input_group.rs
// Foldable groups of the fields of a fastener type.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A group that is seldom needed starts closed. While it holds something
//! that departs from the usual, its title says so.

use eframe::egui::{self, Ui};

use crate::i18n::{fill, tr};

/// How a group shows itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Usual {
    /// The fields that every bolt needs; the group starts open.
    Always,
    /// A group for special cases, with `true` while one of them is in use.
    Seldom(bool),
}

pub(super) fn show(ui: &mut Ui, title: &'static str, usual: Usual, add: impl FnOnce(&mut Ui)) {
    let text = match usual {
        Usual::Seldom(true) => fill("group.used", &[tr(title)]),
        _ => tr(title).to_string(),
    };
    egui::CollapsingHeader::new(egui::RichText::new(text).strong())
        .id_salt(title)
        .default_open(usual != Usual::Seldom(false))
        .show(ui, add);
}
