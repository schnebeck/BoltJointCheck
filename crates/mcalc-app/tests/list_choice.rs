// MCalc - crates/mcalc-app/tests/list_choice.rs
// Tests of the choice from a long list: the thread sizes.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Fable 5.2
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

mod drawn;

use drawn::Drawn;
use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use mcalc_app::i18n::tr;
use mcalc_app::texts::size_name;
use mcalc_app::ui::list_choice;
use mcalc_app::ui::type_choice;
use mcalc_core::data::thread;
use mcalc_core::fastener::Fastener;

const FRAME_SECONDS: f64 = 0.02;
/// Frames after which a scrolling list has come to rest.
const SETTLE_FRAMES: usize = 60;
const WIDTH: f32 = 70.0;
/// Upper bound of wheel steps on the way to the end of the list.
const WHEEL_STEPS: usize = 40;
const WHEEL_STEP: f32 = 120.0;

/// The choice of the size in a window, driven frame by frame.
struct Bench {
    context: egui::Context,
    size: f64,
    time: f64,
    drawn: Vec<Drawn>,
}

impl Bench {
    fn new(size: f64) -> Bench {
        let mut bench = Bench {
            context: egui::Context::default(),
            size,
            time: 0.0,
            drawn: Vec::new(),
        };
        bench.frame(Vec::new());
        bench
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += FRAME_SECONDS;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 900.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut size = self.size;
        let mut output = self.context.run_ui(input, |ui| {
            let sizes = thread::sizes();
            if let Some(picked) = list_choice::pick(ui, "size", WIDTH, size, sizes, size_name) {
                size = picked;
            }
        });
        output.textures_delta.clear();
        self.size = size;
        self.drawn = drawn::texts(&output.shapes);
    }

    fn settle(&mut self) {
        for _ in 0..SETTLE_FRAMES {
            self.frame(Vec::new());
        }
    }

    fn places(&self, text: &str) -> Vec<Pos2> {
        let named = self.drawn.iter().filter(|drawn| drawn.text == text);
        named.map(|drawn| drawn.at).collect()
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
        self.settle();
    }

    /// Opens the list by a click on the button, which shows the current size.
    fn open(&mut self) {
        let button = self.places(&size_name(self.size));
        assert_eq!(button.len(), 1, "the closed choice shows its size once");
        self.click(button[0]);
    }

    fn wheel_down(&mut self, at: Pos2) {
        let wheel = Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: Vec2::new(0.0, -WHEEL_STEP),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(at), wheel]);
        self.settle();
    }
}

/// Name of the largest size of the table.
fn last_size() -> String {
    size_name(thread::sizes().last().expect("sizes"))
}

#[test]
fn the_open_list_shows_the_current_size() {
    let mut bench = Bench::new(12.0);
    bench.open();
    // Once on the button, once in the list.
    assert_eq!(bench.places("M12").len(), 2);
    // Sizes on both sides of it are in view, the ends of the list are not.
    assert_eq!(bench.places("M10").len(), 1);
    assert_eq!(bench.places("M16").len(), 1);
    assert!(bench.places("M1").is_empty());
    assert!(bench.places(&last_size()).is_empty());
}

#[test]
fn the_list_opens_at_the_last_size_too() {
    let last = thread::sizes().last().expect("sizes");
    let mut bench = Bench::new(last);
    bench.open();
    assert_eq!(bench.places(&last_size()).len(), 2);
}

#[test]
fn the_wheel_reaches_every_size() {
    let mut bench = Bench::new(12.0);
    bench.open();
    let in_list = bench.places("M16")[0];
    let mut steps = 0;
    let name = last_size();
    while bench.places(&name).is_empty() && steps < WHEEL_STEPS {
        bench.wheel_down(in_list);
        steps += 1;
    }
    let last = bench.places(&name);
    assert_eq!(
        last.len(),
        1,
        "the last size is in view after {steps} steps"
    );
    bench.click(last[0]);
    assert_eq!(Some(bench.size), thread::sizes().last());
    // The choice closed and shows the picked size.
    assert_eq!(bench.places(&name).len(), 1);
    assert!(bench.places("M12").is_empty());
}

#[test]
fn a_type_names_its_thread_in_the_list() {
    let coarse = Fastener::example();
    let fine = Fastener {
        name: "Flange bolts".to_string(),
        diameter: 16.0,
        pitch: 1.5,
        ..Fastener::example()
    };
    let types = [coarse, fine];
    assert_eq!(type_choice::entry(&types, 0), "M12");
    let named = type_choice::entry(&types, 1);
    assert!(named.starts_with("Flange bolts (M16"), "{named}");
    assert!(named.ends_with("1,5)"), "{named}");
    assert_eq!(type_choice::entry(&types, 2), tr("fastener.missing"));
}
