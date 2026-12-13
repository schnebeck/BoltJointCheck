// MCalc - crates/mcalc-app/src/ui/type_choice.rs
// Choice of the fastener type of a bolt pattern.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! A pattern chooses among the fastener types of the joint; size, thread and
//! strength belong to the type and are set in its form. The list therefore
//! names the thread of every type and can end with an entry that brings the
//! form of the chosen type into view.

use eframe::egui::Ui;
use mcalc_core::fastener::Fastener;

use super::input_fasteners;
use super::list_choice::{self, Picked};
use crate::i18n::{fill, tr};
use crate::texts::thread_name;

/// Width of the choice in a form.
pub const WIDTH: f32 = 130.0;

/// Name of a fastener type in the list. A type that is not named after its
/// thread shows the thread behind its name.
pub fn entry(fasteners: &[Fastener], index: usize) -> String {
    let Some(kind) = fasteners.get(index) else {
        return tr("fastener.missing").to_string();
    };
    let thread = thread_name(kind.diameter, kind.pitch);
    if kind.name == thread {
        thread
    } else {
        fill("fastener.entry", &[&kind.name, &thread])
    }
}

/// Choice of the fastener type. `salt` tells the choices of the rows apart.
/// With `leads` the list ends with the entry that leads to the form.
pub fn show(
    ui: &mut Ui,
    salt: usize,
    width: f32,
    chosen: &mut usize,
    fasteners: &[Fastener],
    leads: bool,
) {
    let salt = ("pattern_fastener", salt);
    let all = 0..fasteners.len();
    let name = |index: usize| entry(fasteners, index);
    let action = leads.then(|| tr("fastener.edit"));
    match list_choice::pick_or(ui, salt, width, *chosen, all, name, action) {
        Picked::Option(index) => *chosen = index,
        Picked::Action => input_fasteners::reveal(ui.ctx(), *chosen),
        Picked::Nothing => {}
    }
}
