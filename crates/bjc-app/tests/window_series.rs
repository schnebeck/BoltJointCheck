// BoltJointCheck - crates/bjc-app/tests/window_series.rs
// The window of a series: chart, choice and taking a variant over.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::app;
use bjc_app::i18n::tr;
use bjc_app::samples;
use bjc_app::session::Session;
use bjc_app::texts::plain_number;
use bjc_core::series::range::Range;
use bjc_core::series::Kind;
use eframe::egui::{self, Event, Pos2, Shape};

const SIZE: egui::Vec2 = egui::vec2(1500.0, 950.0);

fn places(shape: &Shape, wanted: &str, found: &mut Vec<Pos2>) {
    match shape {
        Shape::Text(text) if text.galley.text() == wanted => {
            found.push(text.visual_bounding_rect().center());
        }
        Shape::Vec(shapes) => {
            for inner in shapes {
                places(inner, wanted, found);
            }
        }
        _ => {}
    }
}

struct Desk {
    context: egui::Context,
    session: Session,
    shapes: Vec<Shape>,
}

impl Desk {
    fn input(events: Vec<Event>) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, SIZE)),
            events,
            ..Default::default()
        }
    }

    fn frame(&mut self, input: egui::RawInput) {
        let session = &mut self.session;
        let mut output = self.context.run_ui(input, |ui| app::draw(ui, session));
        output.textures_delta.clear();
        self.shapes = output.shapes.into_iter().map(|shape| shape.shape).collect();
    }

    fn find(&self, text: &str) -> Vec<Pos2> {
        let mut found = Vec::new();
        for shape in &self.shapes {
            places(shape, text, &mut found);
        }
        found
    }

    fn click(&mut self, text: &str) {
        let found = self.find(text);
        let place = *found.last().unwrap_or_else(|| panic!("no text {text}"));
        self.frame(Desk::input(vec![Event::PointerMoved(place)]));
        for pressed in [true, false] {
            self.frame(Desk::input(vec![Event::PointerButton {
                pos: place,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }]));
        }
        self.frame(Desk::input(Vec::new()));
        self.frame(Desk::input(Vec::new()));
    }
}

fn desk(session: Session) -> Desk {
    let mut desk = Desk {
        context: egui::Context::default(),
        session,
        shapes: Vec::new(),
    };
    for _ in 0..3 {
        desk.frame(Desk::input(Vec::new()));
    }
    desk
}

impl Desk {
    fn press(&mut self, place: Pos2) {
        self.frame(Desk::input(vec![Event::PointerMoved(place)]));
        for pressed in [true, false] {
            self.frame(Desk::input(vec![Event::PointerButton {
                pos: place,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }]));
        }
        self.frame(Desk::input(Vec::new()));
        self.frame(Desk::input(Vec::new()));
    }
}

#[test]
fn a_chosen_variant_goes_into_the_joint_and_undo_brings_it_back() {
    let mut desk = desk(Session::default());
    let before = desk.session.joint.clone();
    let last = before.bodies.len() - 1;
    desk.click(tr("series.title"));
    assert!(!desk.find(tr("series.change")).is_empty());
    // The queue needs the check box.
    desk.click(tr("series.queue"));
    assert!(desk.session.queue.entries().is_empty());
    // The place on the axis below the greatest thickness.
    let own = before.bodies[last].thickness;
    let range = Range::around(Kind::Thickness, own);
    let values = range.values(Kind::Thickness).expect("values");
    let value = *values.last().expect("value");
    let number = *desk.find(&plain_number(value)).last().expect("number");
    desk.press(number - egui::vec2(0.0, 80.0));
    desk.click(tr("series.apply"));
    assert_eq!(desk.session.joint.bodies[last].thickness, value);
    assert!(desk.session.joint.fasteners[0].bolt_length > before.fasteners[0].bolt_length);
    assert!(desk.find(tr("series.apply")).is_empty(), "still open");
    assert!(desk.session.undo());
    assert_eq!(desk.session.joint, before);
}

#[test]
fn every_sample_opens_the_window() {
    for sample in samples::ALL {
        let mut session = Session::default();
        session.show_sample(sample).expect("sample");
        let mut desk = desk(session);
        desk.click(tr("series.title"));
        assert!(!desk.find(tr("series.change")).is_empty(), "{}", sample.key);
        assert!(!desk.find(tr("series.axis")).is_empty(), "{}", sample.key);
    }
}
