// BoltJointCheck - crates/bjc-app/tests/number_field.rs
// Tests of the number field: decimal marks, selection by click, cursor by a
// second click, the delete key and arithmetic expressions.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::ui::number_field::{parsed, show, shown, Digits};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect};

const FRAME_SECONDS: f64 = 0.02;

/// One field in a window, driven frame by frame.
struct Bench {
    context: egui::Context,
    value: f64,
    rect: Rect,
    time: f64,
    /// True while the window is the active one.
    active: bool,
}

impl Bench {
    fn new(value: f64) -> Bench {
        let mut bench = Bench {
            context: egui::Context::default(),
            value,
            rect: Rect::NOTHING,
            time: 0.0,
            active: true,
        };
        bench.frame(Vec::new());
        bench
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += FRAME_SECONDS;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 200.0))),
            time: Some(self.time),
            focused: self.active,
            events,
            ..Default::default()
        };
        let mut value = self.value;
        let mut rect = self.rect;
        let mut output = self.context.run_ui(input, |ui| {
            rect = show(ui, &mut value, Digits::Decimal).rect;
        });
        output.textures_delta.clear();
        self.value = value;
        self.rect = rect;
    }

    fn click(&mut self, at: Pos2) {
        let button = |pressed| Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(Vec::new());
    }

    fn press(&mut self, key: Key) {
        let event = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![event(true), event(false)]);
        self.frame(Vec::new());
    }

    fn write(&mut self, text: &str) {
        self.frame(vec![Event::Text(text.to_string())]);
        self.frame(Vec::new());
    }
}

#[test]
fn values_are_shown_with_the_comma() {
    assert_eq!(shown(120.0, Digits::Decimal), "120,0");
    assert_eq!(shown(0.12, Digits::Decimal), "0,12");
    assert_eq!(shown(3.885, Digits::Decimal), "3,885");
    assert_eq!(shown(-40.0, Digits::Decimal), "-40,0");
    assert_eq!(shown(-0.0004, Digits::Decimal), "0,0");
    assert_eq!(shown(8.0, Digits::Whole), "8");
}

#[test]
fn point_and_comma_both_mark_the_decimals() {
    assert_eq!(parsed("1,5"), Some(1.5));
    assert_eq!(parsed("1.5"), Some(1.5));
    assert_eq!(parsed(" -0,25 "), Some(-0.25));
    assert_eq!(parsed("12"), Some(12.0));
    assert_eq!(parsed("1.234,5"), None);
    assert_eq!(parsed(""), None);
    assert_eq!(parsed("abc"), None);
}

#[test]
fn a_click_selects_the_number_and_typing_replaces_it() {
    let mut bench = Bench::new(120.0);
    bench.click(bench.rect.center());
    bench.write("7.5");
    assert_eq!(bench.value, 7.5);
    bench.press(Key::Enter);
    bench.write("9");
    assert_eq!(bench.value, 7.5);
}

#[test]
fn a_second_click_puts_the_cursor_under_the_pointer() {
    let mut bench = Bench::new(120.0);
    let start = bench.rect.left_center() + egui::vec2(1.0, 0.0);
    bench.click(start);
    bench.click(start);
    bench.write("9");
    assert_eq!(bench.value, 9120.0);
}

#[test]
fn the_delete_key_sets_a_selected_number_to_zero() {
    let mut bench = Bench::new(120.0);
    bench.click(bench.rect.center());
    bench.press(Key::Delete);
    assert_eq!(bench.value, 0.0);
    // The zero is selected again, so a digit replaces it.
    bench.write("4");
    assert_eq!(bench.value, 4.0);
}

#[test]
fn keys_typed_one_by_one_build_the_number() {
    let mut bench = Bench::new(200.0);
    bench.click(bench.rect.center());
    for key in ["1", "2", "0", ".", "5"] {
        bench.write(key);
    }
    assert_eq!(bench.value, 120.5);
    bench.press(Key::Tab);
    assert_eq!(bench.value, 120.5);
}

#[test]
fn a_click_into_a_window_that_is_not_active_selects_the_number_as_well() {
    let mut bench = Bench::new(200.0);
    bench.active = false;
    bench.click(bench.rect.center());
    bench.active = true;
    bench.frame(Vec::new());
    for key in ["3", ",", "2", "5"] {
        bench.write(key);
    }
    assert_eq!(bench.value, 3.25);
}

#[test]
fn an_expression_counts_when_the_field_gives_up_the_keyboard() {
    let mut bench = Bench::new(120.0);
    bench.click(bench.rect.center());
    bench.write("2*(3+4)");
    // While the expression is typed, the field keeps its value.
    assert_eq!(bench.value, 120.0);
    bench.press(Key::Enter);
    assert_eq!(bench.value, 14.0);
}

#[test]
fn an_expression_with_comma_decimals_counts_on_a_click_elsewhere() {
    let mut bench = Bench::new(120.0);
    bench.click(bench.rect.center());
    bench.write("sqr(2,25) * 2");
    bench.click(Pos2::new(300.0, 150.0));
    assert_eq!(bench.value, 3.0);
}

#[test]
fn an_expression_without_value_keeps_the_value() {
    let mut bench = Bench::new(120.0);
    bench.click(bench.rect.center());
    bench.write("(1/0");
    bench.press(Key::Enter);
    assert_eq!(bench.value, 120.0);
    bench.click(bench.rect.center());
    bench.write("1/0");
    bench.press(Key::Enter);
    assert_eq!(bench.value, 120.0);
    // Typed key by key, the digits before the operator count for a moment;
    // the failed expression gives the old value back.
    bench.click(bench.rect.center());
    for key in ["5", "/", "0"] {
        bench.write(key);
    }
    assert_eq!(bench.value, 5.0);
    bench.press(Key::Enter);
    assert_eq!(bench.value, 120.0);
    // A plain number replaces the failed expression.
    bench.click(bench.rect.center());
    bench.write("8");
    bench.press(Key::Enter);
    assert_eq!(bench.value, 8.0);
}
