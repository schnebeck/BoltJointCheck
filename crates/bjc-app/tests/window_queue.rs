// BoltJointCheck - crates/bjc-app/tests/window_queue.rs
// Test: the window of the queue starts it and opens a project with its result.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::time::{Duration, Instant};

use bjc_app::app;
use bjc_app::i18n::{fill, tr};
use bjc_app::queue::entry::Standing;
use bjc_app::queue::kept::Ending;
use bjc_app::queue::plan::Plan;
use bjc_app::queue::Queue;
use bjc_app::samples;
use bjc_app::session::Session;
use eframe::egui::{self, Event, Pos2, Shape, ViewportEvent};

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

/// A window with one project in the queue.
fn desk(name: &str) -> (Desk, PathBuf) {
    let own = format!("boltjointcheck-window-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(own);
    std::fs::create_dir_all(&folder).expect("folder");
    let path = folder.join("flange.bjc");
    let project = samples::PATTERN.project().expect("sample");
    project.save(&path).expect("project");
    let mut session = Session::default();
    session.queue = Queue::new(Plan {
        awake: false,
        ..Plan::default()
    });
    session.queue.add(&[path]);
    session.queue_view.shown = true;
    let mut desk = Desk {
        context: egui::Context::default(),
        session,
        shapes: Vec::new(),
    };
    for _ in 0..3 {
        desk.frame(Desk::input(Vec::new()));
    }
    (desk, folder)
}

#[test]
fn a_finished_project_opens_with_its_result() {
    let (mut desk, folder) = desk("open");
    assert_eq!(desk.find(tr("queue.ready")).len(), 1);
    // The test program stands in for the one that calculates: the queue
    // runs with the real one.
    let program = PathBuf::from(env!("CARGO_BIN_EXE_boltjointcheck"));
    desk.session.queue.start(&program, Default::default());
    let start = Instant::now();
    while desk.session.queue.is_running() {
        assert!(start.elapsed() < Duration::from_secs(60), "no end");
        std::thread::sleep(Duration::from_millis(20));
        desk.session.queue.poll(&program);
    }
    let standing = desk.session.queue.entries()[0].standing();
    assert_eq!(standing, Standing::Done(Ending::Fulfilled));
    desk.frame(Desk::input(Vec::new()));
    assert!(!desk.find(tr("queue.fulfilled")).is_empty());
    assert!(!desk.find(&fill("queue.start_open", &["0"])).is_empty());
    desk.click("flange");
    desk.click(tr("queue.show"));
    assert!(desk.session.is_confirmed());
    // The window folds up and leaves the view to the project.
    std::thread::sleep(Duration::from_millis(300));
    for _ in 0..3 {
        desk.frame(Desk::input(Vec::new()));
    }
    assert!(desk.find(tr("queue.show")).is_empty());
    assert!(!desk.find(tr("queue.title")).is_empty());
    assert_eq!(desk.session.file, Some(folder.join("flange.bjc")));
    std::fs::remove_dir_all(folder).expect("cleaned");
}

#[test]
fn closing_asks_while_the_queue_calculates() {
    let (mut desk, folder) = desk("close");
    // Any program that does not end soon will do.
    let sleeper = folder.join("sleeper");
    std::fs::write(&sleeper, "#!/bin/sh\nexec sleep 30\n").expect("script");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(&sleeper, mode).expect("mode");
    }
    desk.session.queue.start(&sleeper, Default::default());
    let mut input = Desk::input(Vec::new());
    let own = input.viewports.entry(egui::ViewportId::ROOT).or_default();
    own.events.push(ViewportEvent::Close);
    desk.frame(input);
    assert!(desk.session.queue_view.closing);
    desk.frame(Desk::input(Vec::new()));
    desk.click(tr("queue.closing_stay"));
    assert!(desk.session.queue.is_running() && !desk.session.closing);
    desk.session.queue_view.closing = true;
    desk.frame(Desk::input(Vec::new()));
    desk.frame(Desk::input(Vec::new()));
    desk.click(tr("queue.closing_end"));
    assert!(!desk.session.queue.is_running() && desk.session.closing);
    std::fs::remove_dir_all(folder).expect("cleaned");
}
