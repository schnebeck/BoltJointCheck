// BoltJointCheck - crates/bjc-app/tests/window_sizing.rs
// The window that suggests a bolt, driven like by a user.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use bjc_app::i18n::tr;
use bjc_app::samples;
use bjc_app::ui::sizing_window;
use eframe::egui::{self, Event, Pos2, Shape};

const SIZE: egui::Vec2 = egui::vec2(1500.0, 950.0);

/// The middle of every text on the screen that reads `wanted`.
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
    joint: bjc_core::model::Joint,
    shapes: Vec<Shape>,
}

impl Desk {
    fn frame(&mut self, events: Vec<Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, SIZE)),
            events,
            ..Default::default()
        };
        let joint = &mut self.joint;
        let mut output = self.context.run_ui(input, |ui| {
            sizing_window::button(ui, joint);
            sizing_window::show(ui, joint, false);
        });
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

    fn click(&mut self, place: Pos2) {
        self.frame(vec![Event::PointerMoved(place)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: place,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }]);
        }
        // The window settles its size in the frames after it opens.
        self.frame(Vec::new());
        self.frame(Vec::new());
    }
}

#[test]
fn a_chosen_bolt_goes_into_the_joint() {
    let joint = samples::PATTERN.project().expect("sample").joint;
    let mut desk = Desk {
        context: egui::Context::default(),
        joint: joint.clone(),
        shapes: Vec::new(),
    };
    desk.frame(Vec::new());
    let open = desk.find(tr("sizing.open"))[0];
    desk.click(open);
    // The present bolt is the suggestion, so there is nothing to take over.
    let apply = desk.find(tr("sizing.apply"))[0];
    desk.click(apply);
    assert_eq!(desk.joint, joint);
    // The cell in the row of M16 below the head of the present class.
    let row = desk.find("M16")[0].y;
    let column = desk.find("8.8")[0].x;
    desk.click(egui::pos2(column, row));
    let apply = desk.find(tr("sizing.apply"))[0];
    desk.click(apply);
    assert_eq!(desk.joint.fasteners[0].diameter, 16.0);
    assert_eq!(desk.joint.fasteners[0].name, "M16");
    assert!(desk.find(tr("sizing.apply")).is_empty(), "still open");
}
