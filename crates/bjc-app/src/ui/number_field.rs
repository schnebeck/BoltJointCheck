// BoltJointCheck - crates/bjc-app/src/ui/number_field.rs
// Number field of the input tables: a text field that shows its value with
// the decimal mark of the user's language.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Behaviour of the field:
//! - Point and comma both mark the decimals while typing; a field without
//!   the keyboard shows the mark of the user's language.
//! - Taking the keyboard, by a click or by the tabulator, selects the whole
//!   number. A further click, also the second one of a double click, puts
//!   the cursor where the pointer is.
//! - The delete key on a wholly selected number sets the value to zero.
//! - A plain number counts while it is typed. An arithmetic expression
//!   counts when the field gives up the keyboard, by the enter key, the
//!   tabulator or a click elsewhere; the field then shows its value. An
//!   expression without value leaves the value as it was and stays in the
//!   field in the colour of errors, with the reason as tooltip, until it is
//!   edited or the value changes otherwise.

use eframe::egui::text::CCursorRange;
use eframe::egui::{Id, Key, Modifiers, Response, TextEdit, Ui};

use crate::expression::{self, Problem};
use crate::i18n::{fill, tr};

const MAX_DECIMALS: usize = 3;
const POINT: char = '.';
const COMMA: char = ',';

/// How a field writes its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Digits {
    /// At least one decimal and at most `MAX_DECIMALS`.
    Decimal,
    /// No decimals.
    Whole,
}

/// Text of a value in the user's language.
pub fn shown(value: f64, digits: Digits) -> String {
    if digits == Digits::Whole {
        return format!("{:.0}", value.round() + 0.0);
    }
    let fixed = format!("{value:.MAX_DECIMALS$}");
    let short = fixed.trim_end_matches('0');
    let mut text = short.to_string();
    if text.ends_with(POINT) {
        text.push('0');
    }
    // A value that rounds to zero carries no sign.
    if text.trim_start_matches('-') == "0.0" {
        text = "0.0".to_string();
    }
    text.replace(POINT, tr("format.decimal"))
}

/// Value of a typed text. Point and comma both mark the decimals.
pub fn parsed(text: &str) -> Option<f64> {
    let plain: String = text
        .trim()
        .replace(tr("format.minus"), "-")
        .chars()
        .map(|sign| if sign == COMMA { POINT } else { sign })
        .collect();
    if plain.matches(POINT).count() > 1 {
        return None;
    }
    let value = plain.parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

/// State of a field while it has the keyboard.
#[derive(Clone, Default)]
struct Edit {
    text: String,
    /// The field has just taken the keyboard and the pointer button that
    /// gave it is still down.
    fresh: bool,
    /// Value of the field when the edit began. The digits before an
    /// operator count while they are typed; an expression without value
    /// gives this value back.
    start: f64,
}

/// Expression that gave no value, kept for the value the field held.
#[derive(Clone, Default)]
struct Failed {
    text: String,
    message: String,
    value: f64,
}

/// The value of a typed expression, taken when the field gives up the
/// keyboard. Returns true if the value changed.
fn commit(ui: &Ui, id: Id, edit: &Edit, value: &mut f64, digits: Digits) -> bool {
    let text = edit.text.as_str();
    if text.trim().is_empty() || parsed(text).is_some() {
        return false;
    }
    let result = match digits {
        Digits::Decimal => expression::evaluate(text),
        Digits::Whole => expression::evaluate_whole(text),
    };
    match result {
        Ok(result) => {
            let changed = result != *value;
            *value = result;
            changed
        }
        Err(problem) => {
            let changed = edit.start != *value;
            *value = edit.start;
            fail(ui, id, text, edit.start, digits, &problem);
            changed
        }
    }
}

fn fail(ui: &Ui, id: Id, text: &str, value: f64, digits: Digits, problem: &Problem) {
    let kept = shown(value, digits);
    let failed = Failed {
        text: text.to_string(),
        message: fill("expression.kept", &[&problem.message(), &kept]),
        value,
    };
    ui.data_mut(|data| data.insert_temp(id, failed));
}

/// The failed expression of the field, while the field still holds the
/// value it had then.
fn failure(ui: &Ui, id: Id, value: f64) -> Option<Failed> {
    let failed: Option<Failed> = ui.data(|data| data.get_temp(id));
    let current = failed.filter(|failed| failed.value.to_bits() == value.to_bits());
    if current.is_none() {
        ui.data_mut(|data| data.remove_temp::<Failed>(id));
    }
    current
}

fn select_all(ui: &Ui, id: Id, text: &str) {
    let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    let range = CCursorRange::select_all_str(text);
    state.cursor.set_char_range(Some(range));
    state.store(ui.ctx(), id);
}

/// True if the delete key is pressed on a wholly selected text. The key is
/// taken away from the text field.
fn cleared(ui: &Ui, id: Id, text: &str) -> bool {
    let state = TextEdit::load_state(ui.ctx(), id);
    let range = state.and_then(|state| state.cursor.char_range());
    let whole = range.is_some_and(|range| !text.is_empty() && range.slice_str(text) == text);
    whole && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Delete))
}

/// Draws the field. The response reports a change of the value.
pub fn show(ui: &mut Ui, value: &mut f64, digits: Digits) -> Response {
    let id = ui.next_auto_id();
    ui.skip_ahead_auto_ids(1);
    let focused = ui.memory(|memory| memory.has_focus(id));
    let stored: Option<Edit> = ui.data(|data| data.get_temp(id));
    let mut changed = false;
    // The keyboard went to another field before this one was drawn.
    if let (false, Some(left)) = (focused, &stored) {
        changed = commit(ui, id, left, value, digits);
        ui.data_mut(|data| data.remove_temp::<Edit>(id));
    }
    let kept = stored.filter(|_| focused);
    // An edit begins in the frame in which the field takes the keyboard.
    let begins = kept.is_none();
    let failed = failure(ui, id, *value);
    let mut edit = kept.unwrap_or_else(|| Edit {
        text: failed
            .as_ref()
            .map_or_else(|| shown(*value, digits), |failed| failed.text.clone()),
        fresh: false,
        start: *value,
    });
    if focused && cleared(ui, id, &edit.text) {
        *value = 0.0;
        edit.text = shown(0.0, digits);
        select_all(ui, id, &edit.text);
        changed = true;
    }
    let mut field = TextEdit::singleline(&mut edit.text)
        .id(id)
        .desired_width(ui.spacing().interact_size.x)
        .clip_text(false);
    if failed.is_some() {
        field = field.text_color(ui.visuals().error_fg_color);
    }
    let output = field.show(ui);
    let mut response = output.response.response.clone();
    if let Some(failed) = &failed {
        response = response.on_hover_text(&failed.message);
    }
    if response.changed() {
        ui.data_mut(|data| data.remove_temp::<Failed>(id));
        if let Some(typed) = parsed(&edit.text) {
            *value = typed;
            changed = true;
        }
    }
    // The focus of the field counts, also while the window itself is not
    // the active one.
    if !ui.memory(|memory| memory.has_focus(id)) {
        if !begins {
            changed |= commit(ui, id, &edit, value, digits);
        }
        ui.data_mut(|data| data.remove_temp::<Edit>(id));
        return marked(response, changed);
    }
    if begins {
        edit.fresh = true;
    }
    let pointer_down = ui.input(|input| input.pointer.any_down());
    let pointer = ui.input(|input| input.pointer.interact_pos());
    if let (true, Some(pointer)) = (response.double_clicked(), pointer) {
        let cursor = output.galley.cursor_from_pos(pointer - output.galley_pos);
        let mut state = output.state.clone();
        state.cursor.set_char_range(Some(CCursorRange::one(cursor)));
        state.store(ui.ctx(), id);
        // The field is drawn already; the next frame shows the cursor.
        ui.ctx().request_repaint();
    } else if edit.fresh && !pointer_down {
        select_all(ui, id, &edit.text);
        edit.fresh = false;
        ui.ctx().request_repaint();
    }
    ui.data_mut(|data| data.insert_temp(id, edit));
    marked(response, changed)
}

fn marked(mut response: Response, changed: bool) -> Response {
    if changed {
        response.mark_changed();
    }
    response
}

/// Field for a count of at least one.
pub fn count(ui: &mut Ui, value: &mut usize, largest: usize) -> Response {
    let mut number = *value as f64;
    let response = show(ui, &mut number, Digits::Whole);
    if response.changed() {
        *value = (number.round().max(1.0) as usize).min(largest);
    }
    response
}
