// BoltJointCheck - crates/bjc-app/src/ui/list_choice.rs
// Choice of one option from a list that opens below a button.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The open list is as tall as `LIST_HEIGHT` allows. A list that holds more
//! shows a scroll bar that stays visible without the pointer, and as it
//! opens it brings the current option into view.

use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::style::{ScrollStyle, StyleModifier};
use eframe::egui::{Align, ComboBox, Style, Ui};

/// Largest height of the open list in points.
const LIST_HEIGHT: f32 = 420.0;
const BAR_WIDTH: f32 = 10.0;
const BAR_OPACITY: f32 = 0.4;
const HANDLE_OPACITY: f32 = 0.7;

fn list_style(style: &mut Style) {
    style.spacing.scroll = ScrollStyle {
        bar_width: BAR_WIDTH,
        dormant_background_opacity: BAR_OPACITY,
        active_background_opacity: BAR_OPACITY,
        dormant_handle_opacity: HANDLE_OPACITY,
        active_handle_opacity: HANDLE_OPACITY,
        ..ScrollStyle::solid()
    };
}

/// What the user clicked in an open list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Picked<T> {
    Nothing,
    /// Another option than the current one.
    Option(T),
    /// The entry below the options.
    Action,
}

/// Makes the scroll bar of a list visible while the pointer is elsewhere.
pub fn show_scroll_bar(ui: &mut Ui) {
    list_style(ui.style_mut());
}

/// Shows the choice with `current` on its button. Below the options the
/// list offers `action`, an entry that leads elsewhere. `salt` tells the
/// choices of one form apart.
pub fn pick_or<T, S>(
    ui: &mut Ui,
    salt: impl Hash + Debug,
    width: f32,
    current: T,
    options: impl IntoIterator<Item = T>,
    text: impl Fn(T) -> S,
    action: Option<&str>,
) -> Picked<T>
where
    T: Copy + PartialEq,
    S: Into<String>,
{
    let was_open = ui.make_persistent_id(&salt).with("was_open");
    let mut picked = Picked::Nothing;
    let shown = ComboBox::from_id_salt(salt)
        .width(width)
        .height(LIST_HEIGHT)
        .popup_style(StyleModifier::new(list_style))
        .selected_text(text(current).into())
        .show_ui(ui, |ui| {
            let opens = !ui.data(|data| data.get_temp::<bool>(was_open).unwrap_or(false));
            for option in options {
                let chosen = option == current;
                let entry = ui.selectable_label(chosen, text(option).into());
                if chosen && opens {
                    entry.scroll_to_me(Some(Align::Center));
                }
                if entry.clicked() && !chosen {
                    picked = Picked::Option(option);
                }
            }
            if let Some(caption) = action {
                ui.separator();
                if ui.selectable_label(false, caption).clicked() {
                    picked = Picked::Action;
                }
            }
        });
    let open = shown.inner.is_some();
    ui.data_mut(|data| data.insert_temp(was_open, open));
    picked
}

/// Shows the choice with `current` on its button. The result is the option
/// that was clicked, unless it is the current one.
pub fn pick<T, S>(
    ui: &mut Ui,
    salt: impl Hash + Debug,
    width: f32,
    current: T,
    options: impl IntoIterator<Item = T>,
    text: impl Fn(T) -> S,
) -> Option<T>
where
    T: Copy + PartialEq,
    S: Into<String>,
{
    match pick_or(ui, salt, width, current, options, text, None) {
        Picked::Option(option) => Some(option),
        Picked::Nothing | Picked::Action => None,
    }
}
