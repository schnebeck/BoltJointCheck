// MCalc - crates/mcalc-app/src/ui/bolt_choice.rs
// Choice of the bolt of a pattern: its own or one defined above.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A pattern defines its bolt itself or uses the bolt of a pattern above
//! it that defines one; the list names that pattern and shows nothing of
//! its bolt.

use mcalc_core::bolt_share::{own, owner, share, sources};
use mcalc_core::model::Joint;

use super::list_choice;
use crate::i18n::{fill, tr};

pub const WIDTH: f32 = 130.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Own,
    /// The bolt of the pattern with this index.
    Like(usize),
}

/// Text of a choice; `names` are the names of the patterns.
pub fn text(names: &[String], choice: Choice) -> String {
    match choice {
        Choice::Own => tr("bolt.own").to_string(),
        Choice::Like(source) => {
            let name = names.get(source).map_or("", String::as_str);
            fill("bolt.like", &[name])
        }
    }
}

/// The current choice of the pattern `index`.
pub fn current(joint: &Joint, index: usize) -> Choice {
    match owner(joint, index) {
        Some(source) if source != index => Choice::Like(source),
        _ => Choice::Own,
    }
}

/// The choices of the pattern `index`: its own bolt and the bolts above.
pub fn options(joint: &Joint, index: usize) -> Vec<Choice> {
    let above = sources(joint, index).into_iter().map(Choice::Like);
    std::iter::once(Choice::Own).chain(above).collect()
}

/// The choice of the bolt in the row `index`; a pick changes the joint.
pub fn show(ui: &mut eframe::egui::Ui, joint: &mut Joint, index: usize) {
    let names: Vec<String> = joint.patterns.iter().map(|row| row.name.clone()).collect();
    let current = current(joint, index);
    let all = options(joint, index);
    let salt = ("pattern_bolt", index);
    let picked = list_choice::pick(ui, salt, WIDTH, current, all, |choice| text(&names, choice));
    match picked {
        Some(Choice::Own) => {
            own(joint, index);
        }
        Some(Choice::Like(source)) => {
            share(joint, index, source);
        }
        None => {}
    }
}
